use std::sync::Arc;

use moka::future::Cache;

use crate::config::CoreConfig;
use crate::error::{CoreError, Result};
use crate::http::HttpClient;
use crate::instagram::url::{parse_input, parse_shortcode};
use crate::instagram::InstagramClient;
use crate::model::{FetchedTarget, InstagramRef, Post, PostsPage, Profile, ResolvedInput};

/// Application-facing facade. It adds caching and turns an arbitrary pasted
/// input into the right Instagram resource. The Tauri commands only call this
/// type, which keeps the adapter thin and makes a future CLI trivial.
#[derive(Clone)]
pub struct InstagramService {
    client: InstagramClient,
    profiles: Cache<String, Arc<Profile>>,
    posts: Cache<String, Arc<Post>>,
}

impl InstagramService {
    pub fn new(config: CoreConfig) -> Result<Self> {
        let client = InstagramClient::new(config.http.clone(), config.session_id.clone())?;
        let profiles = Cache::builder()
            .max_capacity(256)
            .time_to_live(config.cache.metadata_ttl)
            .build();
        let posts = Cache::builder()
            .max_capacity(512)
            .time_to_live(config.cache.metadata_ttl)
            .build();

        Ok(Self {
            client,
            profiles,
            posts,
        })
    }

    pub fn resolve(input: &str) -> Result<ResolvedInput> {
        let target = parse_input(input)?;
        Ok(ResolvedInput {
            input: input.to_string(),
            canonical_url: target.canonical_url(),
            target,
        })
    }

    pub fn http(&self) -> &HttpClient {
        self.client.http()
    }

    pub async fn fetch_target(&self, input: &str, refresh: bool) -> Result<FetchedTarget> {
        match parse_input(input)? {
            InstagramRef::Profile { username } => Ok(FetchedTarget::Profile(
                self.fetch_profile_by_name(&username, refresh).await?,
            )),
            InstagramRef::Post { shortcode, .. } => Ok(FetchedTarget::Post(
                self.fetch_post_by_shortcode(&shortcode, refresh).await?,
            )),
        }
    }

    pub async fn fetch_profile(&self, input: &str, refresh: bool) -> Result<Profile> {
        match parse_input(input)? {
            InstagramRef::Profile { username } => {
                self.fetch_profile_by_name(&username, refresh).await
            }
            InstagramRef::Post { .. } => Err(CoreError::UnsupportedUrl(
                "this input is a post; use fetch_post instead".into(),
            )),
        }
    }

    async fn fetch_profile_by_name(&self, username: &str, refresh: bool) -> Result<Profile> {
        let key = username.to_ascii_lowercase();
        if !refresh {
            if let Some(profile) = self.profiles.get(&key).await {
                return Ok((*profile).clone());
            }
        }

        let profile = self.client.fetch_profile(username).await?;
        if !profile.is_partial {
            self.profiles.insert(key, Arc::new(profile.clone())).await;
        }
        Ok(profile)
    }

    pub async fn fetch_post(&self, input: &str, refresh: bool) -> Result<Post> {
        let shortcode = match parse_input(input) {
            Ok(InstagramRef::Post { shortcode, .. }) => shortcode,
            Ok(InstagramRef::Profile { .. }) => {
                // `fetch_post` explicitly accepts a bare shortcode as well.
                if input.contains('/') || input.contains('@') || input.contains('.') {
                    return Err(CoreError::UnsupportedUrl(
                        "this input is a profile; use fetch_profile instead".into(),
                    ));
                }
                parse_shortcode(input)?
            }
            Err(error) => return Err(error),
        };

        self.fetch_post_by_shortcode(&shortcode, refresh).await
    }

    async fn fetch_post_by_shortcode(&self, shortcode: &str, refresh: bool) -> Result<Post> {
        let key = shortcode.to_string();
        if !refresh {
            if let Some(post) = self.posts.get(&key).await {
                return Ok((*post).clone());
            }
        }

        let post = self.client.fetch_post(shortcode).await?;
        if !post.is_partial {
            self.posts.insert(key, Arc::new(post.clone())).await;
        }
        Ok(post)
    }

    /// Fetch one page of a profile's grid. `cursor = None` returns the first
    /// page embedded in the profile response; later pages use the feed API.
    pub async fn fetch_profile_posts(
        &self,
        input: &str,
        cursor: Option<&str>,
        refresh: bool,
    ) -> Result<PostsPage> {
        let username = match parse_input(input)? {
            InstagramRef::Profile { username } => username,
            InstagramRef::Post { .. } => {
                return Err(CoreError::UnsupportedUrl(
                    "post URLs do not have a profile grid; use fetch_post instead".into(),
                ))
            }
        };

        if cursor.is_none() {
            let profile = self.fetch_profile_by_name(&username, refresh).await?;
            return Ok(PostsPage {
                posts: profile.posts,
                page_info: profile.posts_page,
            });
        }

        let profile = self.fetch_profile_by_name(&username, false).await?;
        let page = self
            .client
            .fetch_profile_posts(
                &username,
                Some(profile.id.as_str()).filter(|id| !id.is_empty()),
                cursor,
            )
            .await?;

        if !page.posts.is_empty() {
            self.merge_cached_posts(&username, &page).await;
        }

        Ok(page)
    }

    async fn merge_cached_posts(&self, username: &str, page: &PostsPage) {
        let key = username.to_ascii_lowercase();
        let Some(cached) = self.profiles.get(&key).await else {
            return;
        };
        let mut profile = (*cached).clone();
        for post in &page.posts {
            if !profile
                .posts
                .iter()
                .any(|existing| existing.shortcode == post.shortcode)
            {
                profile.posts.push(post.clone());
            }
        }
        profile.posts_page = page.page_info.clone();
        if !profile.is_partial {
            self.profiles.insert(key, Arc::new(profile)).await;
        }
    }

    pub fn set_session_id(&self, session_id: Option<String>) -> Result<()> {
        self.client.http().set_session_id(session_id)
    }

    pub fn has_session(&self) -> bool {
        self.client.http().has_session()
    }

    pub async fn clear_cache(&self) {
        self.profiles.invalidate_all();
        self.posts.invalidate_all();
        self.profiles.run_pending_tasks().await;
        self.posts.run_pending_tasks().await;
    }
}
