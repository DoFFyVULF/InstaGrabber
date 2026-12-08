use chrono::Utc;
use serde_json::Value;
use tracing::debug;

use super::common::{
    bool_value, full_name_from_title, nested_u64, parse_description_counts, parse_page_meta,
    string_at, u64_at, u64_value,
};
use super::post::parse_post_node;
use crate::error::{CoreError, Result};
use crate::instagram::json_extract::{
    find_first, find_timeline, find_user, json_scripts, nested_json_payloads,
};
use crate::model::{BioLink, DataSource, PageInfo, Profile};

pub fn parse_web_profile_info(root: &Value, username: &str) -> Result<Profile> {
    detect_api_error(root)?;

    let user = find_user(root, Some(username))
        .or_else(|| find_user(root, None))
        .ok_or_else(|| {
            CoreError::Parse(format!(
                "web_profile_info response did not contain a user object for @{username}"
            ))
        })?;

    if let Some(actual) = string_at(user, "username") {
        if !actual.eq_ignore_ascii_case(username) {
            return Err(CoreError::ProfileNotFound(username.to_string()));
        }
    }

    let timeline = user
        .get("edge_owner_to_timeline_media")
        .or_else(|| user.get("edge_felix_video_timeline"))
        .or_else(|| find_timeline(root));

    build_profile(user, timeline, username, DataSource::WebProfileInfo)
}

pub fn parse_profile_html(html: &str, username: &str, source: DataSource) -> Result<Profile> {
    let meta = parse_page_meta(html);
    let scripts = json_scripts(
        html,
        &[
            "profile_pic_url",
            "edge_followed_by",
            "xdt_api__v1__feed__user_timeline_graphql_connection",
            "biography",
        ],
    );

    let mut user = None;
    let mut timeline = None;
    for value in &scripts {
        if user.is_none() {
            user = find_user(value, Some(username));
        }
        if timeline.is_none() {
            timeline = find_timeline(value);
        }
    }

    if let Some(user) = user {
        let timeline = timeline
            .or_else(|| user.get("edge_owner_to_timeline_media"))
            .or_else(|| user.get("edge_felix_video_timeline"));
        let mut profile = build_profile(user, timeline, username, source)?;
        merge_open_graph(&mut profile, &meta);
        return Ok(profile);
    }

    if let Some(profile) = profile_from_open_graph(&meta, username) {
        return Ok(profile);
    }

    if html.to_ascii_lowercase().contains("page not found") {
        return Err(CoreError::ProfileNotFound(username.to_string()));
    }

    Err(CoreError::Parse(format!(
        "Instagram page for @{username} did not contain profile metadata"
    )))
}

/// Parse the public profile embed.
///
/// Logged out, Instagram serves the profile page without a timeline, but the
/// embed still carries the first grid inside its `contextJSON` string payload.
/// That is the only anonymous path to real posts, so it is parsed separately
/// from the page and merged in as the grid.
pub fn parse_profile_embed(html: &str, username: &str) -> Result<Profile> {
    let meta = parse_page_meta(html);
    let mut payloads = json_scripts(
        html,
        &["profile_pic_url", "graphql_media", "contextJSON"],
    );

    let nested: Vec<Value> = payloads
        .iter()
        .flat_map(|value| nested_json_payloads(value, 8))
        .collect();
    payloads.extend(nested);

    let context = payloads
        .iter()
        .find_map(|value| find_first(value, is_embed_context));

    let Some(context) = context else {
        if html.to_ascii_lowercase().contains("page not found") {
            return Err(CoreError::ProfileNotFound(username.to_string()));
        }
        return Err(CoreError::Parse(format!(
            "the embed preview for @{username} carried no profile payload"
        )));
    };

    build_embed_profile(context, username, &meta)
}

fn is_embed_context(value: &Value) -> bool {
    let Some(object) = value.as_object() else {
        return false;
    };
    object.contains_key("graphql_media")
        || (object.contains_key("posts_count")
            && object.contains_key("followers_count")
            && object.contains_key("username"))
}

fn build_embed_profile(
    context: &Value,
    username: &str,
    meta: &super::common::PageMeta,
) -> Result<Profile> {
    let actual_username = string_at(context, "username").unwrap_or_else(|| username.to_string());
    let avatar = string_at(context, "profile_pic_url").or_else(|| meta.og_image.clone());

    let mut warnings = Vec::new();
    let mut posts = Vec::new();

    if let Some(items) = context.get("graphql_media").and_then(Value::as_array) {
        for item in items {
            let node = item.get("shortcode_media").unwrap_or(item);
            let Some(shortcode) = super::common::shortcode(node) else {
                continue;
            };
            match parse_post_node(node, Some(&shortcode), Some(context), &mut warnings) {
                Ok(post) => posts.push(post),
                Err(error) => {
                    debug!(shortcode, error = %error, "skipping unparseable embed post");
                }
            }
        }
    }

    let posts_count = u64_at(context, "posts_count").unwrap_or(posts.len() as u64);
    let is_partial = posts_count == 0 || (posts.len() as u64) < posts_count;
    if is_partial {
        warnings.insert(
            0,
            format!(
                "Public preview: {} of {} posts. Add a session in Settings to load the rest of the grid.",
                posts.len(),
                posts_count
            ),
        );
    }

    Ok(Profile {
        id: string_at(context, "owner_id").unwrap_or_default(),
        username: actual_username,
        full_name: string_at(context, "full_name"),
        biography: meta
            .description
            .as_deref()
            .map(clean_description)
            .unwrap_or_default(),
        profile_pic_url: avatar.clone(),
        profile_pic_url_hd: avatar,
        followers: u64_at(context, "followers_count").unwrap_or(0),
        following: 0,
        posts_count,
        is_verified: bool_value(context.get("is_verified"))
            || bool_value(context.get("verified")),
        is_private: bool_value(context.get("is_private")),
        is_business: false,
        category: string_at(context, "category_name"),
        external_url: string_at(context, "external_url"),
        bio_links: Vec::new(),
        posts,
        posts_page: PageInfo::default(),
        source: DataSource::ProfileEmbed,
        fetched_at: Utc::now(),
        is_partial,
        warnings,
    })
}

fn build_profile(
    user: &Value,
    timeline: Option<&Value>,
    username: &str,
    source: DataSource,
) -> Result<Profile> {
    let actual_username = string_at(user, "username").unwrap_or_else(|| username.to_string());
    let id = string_at(user, "id")
        .or_else(|| string_at(user, "pk"))
        .unwrap_or_default();

    let profile_pic_url = string_at(user, "profile_pic_url").or_else(|| {
        user.get("hd_profile_pic_url_info")
            .and_then(|value| string_at(value, "url"))
    });
    let profile_pic_url_hd = string_at(user, "profile_pic_url_hd")
        .or_else(|| {
            user.get("hd_profile_pic_url_info")
                .and_then(|value| string_at(value, "url"))
        })
        .or_else(|| profile_pic_url.clone());

    let followers = nested_u64(user, &["edge_followed_by", "count"])
        .or_else(|| u64_at(user, "follower_count"))
        .unwrap_or(0);
    let following = nested_u64(user, &["edge_follow", "count"])
        .or_else(|| u64_at(user, "following_count"))
        .unwrap_or(0);

    let timeline_count = timeline
        .and_then(|timeline| nested_u64(timeline, &["count"]))
        .or_else(|| {
            timeline
                .and_then(|timeline| timeline.get("edges"))
                .and_then(Value::as_array)
                .map(|edges| edges.len() as u64)
        });

    let posts_count = nested_u64(user, &["edge_owner_to_timeline_media", "count"])
        .or_else(|| u64_at(user, "media_count"))
        .or(timeline_count)
        .unwrap_or(0);

    let mut warnings = Vec::new();
    let mut posts = Vec::new();
    let mut posts_page = PageInfo::default();

    if let Some(timeline) = timeline {
        posts_page = parse_page_info(timeline);
        for node in timeline_nodes(timeline) {
            if let Some(shortcode) = super::common::shortcode(node) {
                match parse_post_node(node, Some(&shortcode), Some(user), &mut warnings) {
                    Ok(post) => posts.push(post),
                    Err(error) => {
                        debug!(shortcode, error = %error, "skipping unparseable profile post");
                    }
                }
            } else {
                warnings.push("One post did not include a shortcode and was skipped.".into());
            }
        }
    }

    let is_partial = posts.is_empty() && posts_count > 0;
    if is_partial {
        warnings.push(
            "Instagram returned the profile header without the post grid. Add a session cookie to load posts."
                .into(),
        );
    }

    let mut bio_links = parse_bio_links(user);
    if bio_links.is_empty() {
        if let Some(url) = string_at(user, "external_url") {
            bio_links.push(BioLink { url, title: None });
        }
    }

    Ok(Profile {
        id,
        username: actual_username.clone(),
        full_name: string_at(user, "full_name")
            .filter(|name| !is_handle_only(name, &actual_username)),
        biography: string_at(user, "biography").unwrap_or_default(),
        profile_pic_url,
        profile_pic_url_hd,
        followers,
        following,
        posts_count,
        is_verified: bool_value(user.get("is_verified")) || bool_value(user.get("verified")),
        is_private: bool_value(user.get("is_private")),
        is_business: bool_value(user.get("is_business_account"))
            || bool_value(user.get("is_business")),
        category: string_at(user, "category_name").or_else(|| string_at(user, "category")),
        external_url: string_at(user, "external_url"),
        bio_links,
        posts,
        posts_page,
        source,
        fetched_at: Utc::now(),
        is_partial,
        warnings,
    })
}

/// Instagram sometimes echoes the handle into `full_name` for stub accounts.
/// A name that is only the handle is not a name.
fn is_handle_only(name: &str, username: &str) -> bool {
    let trimmed = name.trim();
    let trimmed = trimmed
        .trim_start_matches('(')
        .trim_end_matches(')')
        .trim();
    let bare = trimmed.strip_prefix('@').unwrap_or(trimmed);
    bare.eq_ignore_ascii_case(username)
}

fn parse_bio_links(user: &Value) -> Vec<BioLink> {
    let array = user
        .get("bio_links")
        .or_else(|| user.get("links"))
        .and_then(Value::as_array);

    let mut links = Vec::new();
    if let Some(array) = array {
        for link in array {
            let Some(url) = string_at(link, "url").or_else(|| string_at(link, "lynx_url")) else {
                continue;
            };
            if links.iter().any(|existing: &BioLink| existing.url == url) {
                continue;
            }
            links.push(BioLink {
                url,
                title: string_at(link, "title").or_else(|| string_at(link, "link_title")),
            });
        }
    }
    links
}

fn timeline_nodes(timeline: &Value) -> Vec<&Value> {
    if let Some(edges) = timeline.get("edges").and_then(Value::as_array) {
        return edges
            .iter()
            .filter_map(|edge| edge.get("node").or(Some(edge)))
            .collect();
    }
    if let Some(items) = timeline.get("items").and_then(Value::as_array) {
        return items.iter().collect();
    }
    Vec::new()
}

pub fn parse_page_info(timeline: &Value) -> PageInfo {
    let page = timeline.get("page_info");
    let has_more = page
        .and_then(|page| page.get("has_next_page"))
        .map(|value| bool_value(Some(value)))
        .or_else(|| {
            timeline
                .get("more_available")
                .map(|value| bool_value(Some(value)))
        })
        .unwrap_or(false);
    let end_cursor = page
        .and_then(|page| string_at(page, "end_cursor"))
        .or_else(|| {
            timeline
                .get("next_max_id")
                .and_then(|value| u64_value(Some(value)))
                .map(|value| value.to_string())
        })
        .or_else(|| string_at(timeline, "next_max_id"));

    PageInfo {
        has_more,
        end_cursor,
    }
}

fn merge_open_graph(profile: &mut Profile, meta: &super::common::PageMeta) {
    if profile.profile_pic_url_hd.is_none() {
        profile.profile_pic_url_hd = meta.og_image.clone();
    }
    if profile.profile_pic_url.is_none() {
        profile.profile_pic_url = meta.og_image.clone();
    }
    if profile.biography.is_empty() {
        if let Some(description) = &meta.description {
            let cleaned = clean_description(description);
            if !cleaned.is_empty() {
                profile.biography = cleaned;
            }
        }
    }
    if profile.full_name.is_none() {
        profile.full_name = meta.title.as_deref().and_then(full_name_from_title);
    }
}

fn profile_from_open_graph(meta: &super::common::PageMeta, username: &str) -> Option<Profile> {
    let avatar = meta.og_image.clone();
    let (followers, following, posts_count) = meta
        .description
        .as_deref()
        .map(parse_description_counts)
        .unwrap_or((None, None, None));

    if avatar.is_none() && followers.is_none() && following.is_none() && posts_count.is_none() {
        return None;
    }

    let full_name = meta.title.as_deref().and_then(full_name_from_title);
    let mut warnings = vec![
        "Only the public page preview was available. Add a session cookie to load the full profile and post grid."
            .to_string(),
    ];
    if meta.og_image.is_none() {
        warnings.push("The profile photo was not available in the page preview.".into());
    }

    Some(Profile {
        id: String::new(),
        username: username.to_string(),
        full_name,
        biography: meta
            .description
            .as_deref()
            .map(clean_description)
            .unwrap_or_default(),
        profile_pic_url: avatar.clone(),
        profile_pic_url_hd: avatar,
        followers: followers.unwrap_or(0),
        following: following.unwrap_or(0),
        posts_count: posts_count.unwrap_or(0),
        is_verified: false,
        is_private: false,
        is_business: false,
        category: None,
        external_url: None,
        bio_links: Vec::new(),
        posts: Vec::new(),
        posts_page: PageInfo::default(),
        source: DataSource::OpenGraph,
        fetched_at: Utc::now(),
        is_partial: true,
        warnings,
    })
}

fn clean_description(description: &str) -> String {
    // Open Graph descriptions look like:
    // "1.2M Followers, 321 Following, 45 Posts - See Instagram photos and videos from Name (@user)"
    if let Some((_, rest)) = description.split_once(" - ") {
        if !description.contains("Followers") && !description.contains("Following") {
            return rest.trim().to_string();
        }
    }
    String::new()
}

pub fn detect_api_error(root: &Value) -> Result<()> {
    let status = string_at(root, "status");
    let message = string_at(root, "message")
        .or_else(|| string_at(root, "error"))
        .unwrap_or_default();
    let require_login = bool_value(root.get("require_login"));
    let failed = status.as_deref() == Some("fail") || require_login;

    if !failed {
        return Ok(());
    }

    let lower = message.to_ascii_lowercase();
    if lower.contains("wait a few minutes") || lower.contains("rate limit") {
        return Err(CoreError::RateLimited { retry_after: None });
    }
    if lower.contains("login") || lower.contains("checkpoint") || require_login {
        return Err(CoreError::AuthRequired);
    }
    if lower.contains("not found")
        || lower.contains("doesn't exist")
        || lower.contains("does not exist")
    {
        return Err(CoreError::NotFound);
    }
    if message.is_empty() {
        return Err(CoreError::Parse("Instagram request failed".into()));
    }
    Err(CoreError::Parse(message))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile_fixture() -> Value {
        serde_json::json!({
            "status": "ok",
            "data": {
                "user": {
                    "id": "123",
                    "username": "iremkiziltac",
                    "full_name": "Irem Kiziltac",
                    "biography": "Photographer",
                    "profile_pic_url": "https://scontent.cdninstagram.com/avatar.jpg",
                    "profile_pic_url_hd": "https://scontent.cdninstagram.com/avatar_hd.jpg",
                    "edge_followed_by": {"count": 1200000},
                    "edge_follow": {"count": 321},
                    "is_verified": true,
                    "is_private": false,
                    "is_business_account": true,
                    "category_name": "Photographer",
                    "external_url": "https://example.com",
                    "bio_links": [{"url": "https://example.com", "title": "Website"}],
                    "edge_owner_to_timeline_media": {
                        "count": 4567,
                        "page_info": {"has_next_page": true, "end_cursor": "cursor"},
                        "edges": [{
                            "node": {
                                "__typename": "XDTGraphImage",
                                "id": "987",
                                "shortcode": "DgsQ_XeiINd",
                                "display_url": "https://scontent.cdninstagram.com/post.jpg",
                                "dimensions": {"width": 1080, "height": 1350},
                                "edge_media_to_caption": {"edges": [{"node": {"text": "Hello"}}]},
                                "edge_media_preview_like": {"count": 100},
                                "edge_media_to_comment": {"count": 5},
                                "taken_at_timestamp": 1700000000
                            }
                        }]
                    }
                }
            }
        })
    }

    #[test]
    fn parses_web_profile_info() {
        let profile = parse_web_profile_info(&profile_fixture(), "iremkiziltac").unwrap();
        assert_eq!(profile.username, "iremkiziltac");
        assert_eq!(profile.followers, 1_200_000);
        assert_eq!(profile.following, 321);
        assert_eq!(profile.posts_count, 4567);
        assert!(profile.is_verified);
        assert!(profile.is_business);
        assert_eq!(profile.posts.len(), 1);
        assert_eq!(profile.posts[0].shortcode, "DgsQ_XeiINd");
        assert_eq!(profile.posts[0].caption.as_deref(), Some("Hello"));
        assert!(profile.posts_page.has_more);
        assert_eq!(profile.posts_page.end_cursor.as_deref(), Some("cursor"));
    }

    #[test]
    fn parses_profile_html_scripts() {
        let payload = profile_fixture()["data"]["user"].clone();
        let html = format!(
            r#"<html><head><meta property="og:image" content="https://scontent.cdninstagram.com/og.jpg"></head>
            <body><script type="application/json">{{"require":[["RelayPrefetchedStreamCache","next",[],{{"data":{{"user":{payload}}}}}]]}}</script></body></html>"#
        );
        let profile = parse_profile_html(&html, "iremkiziltac", DataSource::ProfilePage).unwrap();
        assert_eq!(profile.username, "iremkiziltac");
        assert_eq!(profile.posts.len(), 1);
    }

    #[test]
    fn parses_embed_grid_from_context_json() {
        let context = serde_json::json!({
            "context": {
                "username": "iremkiziltac",
                "full_name": "Irem Kiziltac",
                "is_verified": true,
                "profile_pic_url": "https://scontent.cdninstagram.com/avatar.jpg",
                "followers_count": 1200,
                "posts_count": 300,
                "graphql_media": [{
                    "shortcode_media": {
                        "__typename": "GraphImage",
                        "id": "1",
                        "shortcode": "DgsQ_XeiINd",
                        "display_url": "https://scontent.cdninstagram.com/post.jpg",
                        "dimensions": {"width": 1080, "height": 1350},
                        "edge_media_to_caption": {"edges": [{"node": {"text": "Embedded"}}]},
                        "edge_liked_by": {"count": 12},
                        "is_video": false,
                        "owner": {"username": "iremkiziltac", "full_name": "Irem Kiziltac"}
                    }
                }]
            }
        });
        let html = format!(
            r#"<html><head><meta property="og:image" content="https://scontent.cdninstagram.com/og.jpg"></head>
            <body><script type="application/json">{{"require":[["PolarisEmbedSimple","init",[],[{{"contextJSON":{}}}]]]}}</script></body></html>"#,
            serde_json::to_string(&context.to_string()).unwrap()
        );

        let profile = parse_profile_embed(&html, "iremkiziltac").unwrap();
        assert_eq!(profile.username, "iremkiziltac");
        assert_eq!(profile.followers, 1200);
        assert_eq!(profile.posts_count, 300);
        assert!(profile.is_verified);
        assert_eq!(profile.posts.len(), 1);
        assert_eq!(profile.posts[0].shortcode, "DgsQ_XeiINd");
        assert_eq!(profile.posts[0].caption.as_deref(), Some("Embedded"));
        assert!(profile.is_partial);
        assert!(matches!(profile.source, DataSource::ProfileEmbed));
    }

    #[test]
    fn embed_without_payload_reports_parse_error() {
        let html = r#"<html><body><p>nothing here</p></body></html>"#;
        assert!(parse_profile_embed(html, "iremkiziltac").is_err());
    }

    #[test]
    fn falls_back_to_open_graph() {
        let html = r#"<html><head>
            <meta property="og:image" content="https://scontent.cdninstagram.com/og.jpg">
            <meta property="og:title" content="Irem Kiziltac (@iremkiziltac) • Instagram photos and videos">
            <meta property="og:description" content="1.2M Followers, 321 Following, 456 Posts">
        </head></html>"#;
        let profile = parse_profile_html(html, "iremkiziltac", DataSource::ProfilePage).unwrap();
        assert_eq!(profile.followers, 1_200_000);
        assert!(profile.is_partial);
        assert_eq!(profile.full_name.as_deref(), Some("Irem Kiziltac"));
    }
}
