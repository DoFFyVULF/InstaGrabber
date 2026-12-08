use tracing::debug;

use crate::error::{CoreError, Result};
use crate::http::HttpClient;
use crate::instagram::endpoints;
use crate::instagram::parsers::{
    parse_feed_page, parse_oembed, parse_post_html, parse_post_json, parse_profile_embed,
    parse_profile_html, parse_web_profile_info,
};
use crate::model::{DataSource, PageInfo, Post, PostsPage, Profile};
use crate::HttpConfig;

/// Instagram client with a strategy chain. Instagram changes its public
/// endpoints frequently, so every resource has several independent fallbacks
/// instead of one fragile request.
#[derive(Clone)]
pub struct InstagramClient {
    http: HttpClient,
}

impl InstagramClient {
    pub fn new(config: HttpConfig, session_id: Option<String>) -> Result<Self> {
        Ok(Self {
            http: HttpClient::new(config, session_id)?,
        })
    }

    pub fn http(&self) -> &HttpClient {
        &self.http
    }

    pub async fn fetch_profile(&self, username: &str) -> Result<Profile> {
        let mut best_error = None;
        // Header-only results are kept so a later strategy can attach a grid
        // instead of the whole fetch failing.
        let mut header: Option<Profile> = None;

        match self.profile_from_web_info(username).await {
            Ok(profile) if !profile.posts.is_empty() => return Ok(profile),
            Ok(profile) => header = Some(profile),
            Err(error) if error.is_auth() => {
                best_error = Some(error);
                let _ = self.http.warm_up().await;
                match self.profile_from_web_info(username).await {
                    Ok(profile) if !profile.posts.is_empty() => return Ok(profile),
                    Ok(profile) => header = Some(profile),
                    Err(error) => remember(&mut best_error, error),
                }
            }
            Err(error) => remember(&mut best_error, error),
        }

        let referer = endpoints::profile_referer(username);
        match self
            .http
            .get_text(&endpoints::profile_page(username), Some(&referer))
            .await
        {
            Ok(html) => match parse_profile_html(&html, username, DataSource::ProfilePage) {
                Ok(profile) if !profile.posts.is_empty() => return Ok(profile),
                Ok(profile) => header = Some(fill_header(header, profile)),
                Err(error) => remember(&mut best_error, error),
            },
            Err(error) => remember(&mut best_error, error),
        }

        // The embed is the only anonymous source of the grid: the page ships
        // the header and the API refuses anonymous calls.
        match self
            .http
            .get_text(&endpoints::profile_embed(username), Some(&referer))
            .await
        {
            Ok(html) => match parse_profile_embed(&html, username) {
                Ok(embed) => {
                    let profile = attach_grid(header.take(), embed);
                    if profile.posts.is_empty() {
                        remember(
                            &mut best_error,
                            CoreError::Parse(format!(
                                "@{username} has no posts available without a session"
                            )),
                        );
                        header = Some(profile);
                    } else {
                        return Ok(profile);
                    }
                }
                Err(error) => remember(&mut best_error, error),
            },
            Err(error) => remember(&mut best_error, error),
        }

        if let Some(profile) = header {
            if is_ghost(&profile) {
                return Err(CoreError::ProfileNotFound(username.to_string()));
            }
            return Ok(profile);
        }

        Err(profile_error(username, best_error))
    }

    async fn profile_from_web_info(&self, username: &str) -> Result<Profile> {
        let referer = endpoints::profile_referer(username);
        let value = self
            .http
            .get_json(&endpoints::web_profile_info(username), Some(&referer))
            .await
            .map_err(|error| map_not_found(error, username, false))?;
        parse_web_profile_info(&value, username)
            .map_err(|error| map_not_found(error, username, false))
    }

    /// Fetch one page. `cursor = None` returns the first page already embedded
    /// in the profile response, avoiding an extra request.
    pub async fn fetch_profile_posts(
        &self,
        username: &str,
        user_id: Option<&str>,
        cursor: Option<&str>,
    ) -> Result<PostsPage> {
        if cursor.is_none() {
            let profile = self.fetch_profile(username).await?;
            return Ok(PostsPage {
                posts: profile.posts,
                page_info: profile.posts_page,
            });
        }

        let referer = endpoints::profile_referer(username);
        let cursor = cursor.unwrap_or_default();
        let mut best_error = None;

        if let Some(user_id) = user_id.filter(|id| !id.is_empty()) {
            let url = endpoints::user_feed_by_id(user_id, Some(cursor), 12);
            match self.fetch_feed_page(&url, username, &referer).await {
                Ok(page) => return Ok(page),
                Err(error) => remember(&mut best_error, error),
            }
        }

        let url = endpoints::user_feed_by_username(username, Some(cursor), 12);
        match self.fetch_feed_page(&url, username, &referer).await {
            Ok(page) => Ok(page),
            Err(error) => {
                remember(&mut best_error, error);
                Err(profile_error(username, best_error))
            }
        }
    }

    async fn fetch_feed_page(&self, url: &str, username: &str, referer: &str) -> Result<PostsPage> {
        let value = self.http.get_json(url, Some(referer)).await?;
        parse_feed_page(&value, username)
    }

    pub async fn fetch_post(&self, shortcode: &str) -> Result<Post> {
        let referer = endpoints::post_referer(shortcode);
        let mut best_error = None;

        match self.post_from_json_endpoint(shortcode, &referer).await {
            Ok(post) => return Ok(post),
            Err(error) if error.is_auth() => {
                best_error = Some(error);
                let _ = self.http.warm_up().await;
                match self.post_from_json_endpoint(shortcode, &referer).await {
                    Ok(post) => return Ok(post),
                    Err(error) => remember(&mut best_error, error),
                }
            }
            Err(error) => remember(&mut best_error, error),
        }

        match self
            .http
            .get_text(&endpoints::post_embed(shortcode), Some(&referer))
            .await
        {
            Ok(html) => match parse_post_html(&html, shortcode) {
                Ok(post) => return Ok(post),
                Err(error) => remember(&mut best_error, error),
            },
            Err(error) => remember(&mut best_error, error),
        }

        match self
            .http
            .get_text(&endpoints::post_page(shortcode), Some(&referer))
            .await
        {
            Ok(html) => match parse_post_html(&html, shortcode) {
                Ok(post) => return Ok(post),
                Err(error) => remember(&mut best_error, error),
            },
            Err(error) => remember(&mut best_error, error),
        }

        match self
            .http
            .get_json(&endpoints::post_oembed(shortcode), Some(&referer))
            .await
        {
            Ok(value) => match parse_oembed(&value, shortcode) {
                Ok(post) => return Ok(post),
                Err(error) => remember(&mut best_error, error),
            },
            Err(error) => remember(&mut best_error, error),
        }

        Err(post_error(shortcode, best_error))
    }

    async fn post_from_json_endpoint(&self, shortcode: &str, referer: &str) -> Result<Post> {
        let value = self
            .http
            .get_json(&endpoints::post_open_graph(shortcode), Some(referer))
            .await
            .map_err(|error| map_not_found(error, shortcode, true))?;
        parse_post_json(&value, shortcode).map_err(|error| map_not_found(error, shortcode, true))
    }
}

/// Instagram answers an unknown handle with a stub account: a numeric id, a
/// placeholder avatar, a handful of followers and nothing else. Reporting it as
/// "not found" matches what the web app tells the user.
fn is_ghost(profile: &Profile) -> bool {
    profile.posts.is_empty()
        && profile.posts_count == 0
        && profile.full_name.as_deref().unwrap_or("").trim().is_empty()
        && profile.biography.trim().is_empty()
}

/// Keep the richer of two header-only profiles. Instagram spreads the same
/// account across three payloads, each missing different fields.
fn fill_header(current: Option<Profile>, next: Profile) -> Profile {
    let Some(mut base) = current else {
        return next;
    };
    if base.id.is_empty() {
        base.id = next.id;
    }
    if base.full_name.is_none() {
        base.full_name = next.full_name;
    }
    if base.biography.is_empty() {
        base.biography = next.biography;
    }
    if base.profile_pic_url.is_none() {
        base.profile_pic_url = next.profile_pic_url;
    }
    if base.profile_pic_url_hd.is_none() {
        base.profile_pic_url_hd = next.profile_pic_url_hd;
    }
    if base.followers == 0 {
        base.followers = next.followers;
    }
    if base.following == 0 {
        base.following = next.following;
    }
    if base.posts_count == 0 {
        base.posts_count = next.posts_count;
    }
    if base.category.is_none() {
        base.category = next.category;
    }
    if base.external_url.is_none() {
        base.external_url = next.external_url;
    }
    if base.bio_links.is_empty() {
        base.bio_links = next.bio_links;
    }
    base.is_verified = base.is_verified || next.is_verified;
    base.is_private = base.is_private || next.is_private;
    base.is_business = base.is_business || next.is_business;
    base
}

/// Give the header the grid from the embed payload.
fn attach_grid(header: Option<Profile>, embed: Profile) -> Profile {
    let Some(mut base) = header else {
        return embed;
    };

    base.posts = embed.posts;
    base.posts_page = embed.posts_page;
    if base.posts_count == 0 {
        base.posts_count = embed.posts_count;
    }
    if base.followers == 0 {
        base.followers = embed.followers;
    }
    if base.profile_pic_url.is_none() {
        base.profile_pic_url = embed.profile_pic_url.clone();
    }
    if base.profile_pic_url_hd.is_none() {
        base.profile_pic_url_hd = embed.profile_pic_url_hd;
    }
    if base.full_name.is_none() {
        base.full_name = embed.full_name;
    }

    // The grid is complete only when it matches the account's own count.
    base.is_partial = base.posts.is_empty()
        || base.posts_count == 0
        || (base.posts.len() as u64) < base.posts_count;
    if base.is_partial {
        base.warnings = embed.warnings;
    } else {
        base.warnings.clear();
    }

    base
}

fn remember(best: &mut Option<CoreError>, error: CoreError) {
    debug!(code = error.code(), message = %error, "Instagram strategy failed");
    let replace = best
        .as_ref()
        .map(|current| error_priority(&error) > error_priority(current))
        .unwrap_or(true);
    if replace {
        *best = Some(error);
    }
}

fn error_priority(error: &CoreError) -> u8 {
    match error {
        CoreError::ProfileNotFound(_) | CoreError::PostNotFound(_) => 6,
        CoreError::AuthRequired => 5,
        CoreError::RateLimited { .. } => 4,
        CoreError::Network(_) => 3,
        CoreError::HttpStatus { .. } => 2,
        CoreError::NotFound => 2,
        CoreError::Parse(_) => 1,
        _ => 0,
    }
}

fn map_not_found(error: CoreError, subject: &str, post: bool) -> CoreError {
    if error.is_not_found()
        || matches!(
            error,
            CoreError::ProfileNotFound(_) | CoreError::PostNotFound(_)
        )
    {
        if post {
            CoreError::PostNotFound(subject.to_string())
        } else {
            CoreError::ProfileNotFound(subject.to_string())
        }
    } else {
        error
    }
}

fn profile_error(username: &str, best: Option<CoreError>) -> CoreError {
    match best {
        Some(CoreError::AuthRequired) => CoreError::AuthRequired,
        Some(CoreError::RateLimited { retry_after }) => CoreError::RateLimited { retry_after },
        Some(error) if error.is_not_found() => CoreError::ProfileNotFound(username.to_string()),
        Some(error) => error,
        None => CoreError::Parse(format!("could not load @{username} from Instagram")),
    }
}

fn post_error(shortcode: &str, best: Option<CoreError>) -> CoreError {
    match best {
        Some(CoreError::AuthRequired) => CoreError::AuthRequired,
        Some(CoreError::RateLimited { retry_after }) => CoreError::RateLimited { retry_after },
        Some(error) if error.is_not_found() => CoreError::PostNotFound(shortcode.to_string()),
        Some(error) => error,
        None => CoreError::Parse(format!("could not load post {shortcode} from Instagram")),
    }
}

#[allow(dead_code)]
fn empty_page() -> PostsPage {
    PostsPage {
        posts: Vec::new(),
        page_info: PageInfo::default(),
    }
}
