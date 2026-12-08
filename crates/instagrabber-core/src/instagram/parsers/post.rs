use serde_json::Value;

use super::common::{
    best_url, bool_value, caption_text, comment_count, image_candidates, is_pinned, is_video_node,
    like_count, node_id, normalize_media_url, owner_value, parse_author_object, parse_owner,
    parse_page_meta, shortcode as node_shortcode, string_at, timestamp, u64_at, video_candidates,
    view_count,
};
use super::profile::{detect_api_error, parse_page_info};
use crate::error::{CoreError, Result};
use crate::instagram::json_extract::{find_post, json_scripts};
use crate::model::{MediaCandidate, MediaItem, MediaKind, Post, PostAuthor, PostType, PostsPage};

/// Parse a post from any known JSON shape: mobile API `items`, GraphQL
/// `shortcode_media`, or a post object itself.
pub fn parse_post_json(root: &Value, shortcode: &str) -> Result<Post> {
    detect_api_error(root)?;
    let node = find_post(root, shortcode)
        .or_else(|| find_post_self(root, shortcode))
        .ok_or_else(|| {
            CoreError::Parse(format!(
                "Instagram payload did not contain post {shortcode}"
            ))
        })?;
    let mut warnings = Vec::new();
    parse_post_node(node, Some(shortcode), None, &mut warnings)
}

fn find_post_self<'a>(root: &'a Value, shortcode: &str) -> Option<&'a Value> {
    let object = root.as_object()?;
    let code = object
        .get("shortcode")
        .or_else(|| object.get("code"))
        .and_then(Value::as_str)?;
    (code == shortcode).then_some(root)
}

pub fn parse_post_html(html: &str, shortcode: &str) -> Result<Post> {
    let scripts = json_scripts(
        html,
        &[
            "shortcode_media",
            "xdt_api__v1__media__shortcode__web_info",
            "image_versions2",
            "carousel_media",
            "display_url",
        ],
    );

    for value in &scripts {
        if let Ok(post) = parse_post_json(value, shortcode) {
            return Ok(post);
        }
    }

    let meta = parse_page_meta(html);
    if let Some(post) = post_from_open_graph(&meta, shortcode) {
        return Ok(post);
    }

    if html.to_ascii_lowercase().contains("page not found") {
        return Err(CoreError::PostNotFound(shortcode.to_string()));
    }

    Err(CoreError::Parse(format!(
        "Instagram page did not contain post {shortcode}"
    )))
}

pub fn parse_oembed(root: &Value, shortcode: &str) -> Result<Post> {
    detect_api_error(root)?;

    let thumbnail = string_at(root, "thumbnail_url")
        .and_then(|url| normalize_media_url(&url))
        .ok_or_else(|| CoreError::Parse("oEmbed response has no thumbnail".into()))?;
    let width = u64_at(root, "thumbnail_width")
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or(0);
    let height = u64_at(root, "thumbnail_height")
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or(0);

    let item = MediaItem::new(
        shortcode,
        MediaKind::Image,
        vec![MediaCandidate {
            url: thumbnail,
            width,
            height,
        }],
        None,
    )
    .ok_or_else(|| CoreError::Parse("oEmbed response has no usable media".into()))?;

    let mut post = Post::new(shortcode, PostType::Image, vec![item]);
    post.caption = string_at(root, "title");
    if let Some(author_url) = string_at(root, "author_url") {
        if let Some(username) = super::common::username_from_author_url(&author_url) {
            post.owner = PostAuthor {
                id: String::new(),
                username,
                full_name: string_at(root, "author_name"),
                avatar_url: None,
            };
        }
    }
    post.is_partial = true;
    post.warnings.push(
        "Loaded from Instagram's oEmbed endpoint. Carousel items and exact resolutions may be missing."
            .into(),
    );

    Ok(post)
}

pub fn parse_feed_page(root: &Value, username_hint: &str) -> Result<PostsPage> {
    detect_api_error(root)?;

    let items = root
        .get("items")
        .or_else(|| root.get("feed_items"))
        .and_then(Value::as_array)
        .or_else(|| root.as_array())
        .ok_or_else(|| CoreError::Parse("feed response did not contain items".into()))?;

    let fallback_owner = serde_json::json!({ "username": username_hint });
    let mut posts = Vec::with_capacity(items.len());
    let mut warnings = Vec::new();

    for item in items {
        let Some(shortcode) = node_shortcode(item) else {
            continue;
        };
        match parse_post_node(item, Some(&shortcode), Some(&fallback_owner), &mut warnings) {
            Ok(post) => posts.push(post),
            Err(error) => {
                tracing::debug!(shortcode, error = %error, "skipping unparseable feed post");
            }
        }
    }

    let page_info = parse_page_info(root);
    Ok(PostsPage { posts, page_info })
}

/// Parse one media node. Public so profile and feed parsers can share exactly
/// the same quality-selection logic.
pub fn parse_post_node(
    node: &Value,
    expected_shortcode: Option<&str>,
    fallback_owner: Option<&Value>,
    warnings: &mut Vec<String>,
) -> Result<Post> {
    let shortcode = expected_shortcode
        .map(str::to_string)
        .or_else(|| node_shortcode(node))
        .ok_or_else(|| CoreError::Parse("post node has no shortcode".into()))?;

    let id = node_id(node).unwrap_or_else(|| shortcode.clone());
    let mut media = Vec::new();
    let mut node_warnings = Vec::new();

    let children = carousel_children(node);
    if children.is_empty() {
        if let Some(item) = media_item_from_node(node, id.clone(), &mut node_warnings) {
            media.push(item);
        }
    } else {
        for (index, child) in children.iter().enumerate() {
            let child_id = node_id(child)
                .map(|child_id| format!("{child_id}_{index}"))
                .unwrap_or_else(|| format!("{id}_{index}"));
            if let Some(item) = media_item_from_node(child, child_id, &mut node_warnings) {
                media.push(item);
            }
        }
    }

    if media.is_empty() {
        return Err(CoreError::Parse(format!(
            "post {shortcode} contains no downloadable media"
        )));
    }

    let post_type = post_type(node, &media);
    let mut post = Post::new(shortcode.clone(), post_type, media);
    post.warnings.extend(node_warnings.iter().cloned());
    warnings.extend(node_warnings);

    post.id = id;
    post.caption = caption_text(node);
    post.taken_at = timestamp(
        node.get("taken_at")
            .or_else(|| node.get("taken_at_timestamp")),
    );
    post.like_count = like_count(node);
    post.comment_count = comment_count(node);
    post.view_count = view_count(node);
    post.is_pinned = is_pinned(node);
    post.owner = owner_value(node)
        .and_then(parse_author_object)
        .or_else(|| fallback_owner.and_then(parse_author_object))
        .or_else(|| parse_owner(node))
        .unwrap_or_else(|| PostAuthor::unknown("unknown"));

    // Instagram hides like counts on some posts. A negative sentinel is not
    // useful to the UI, so normalize it away.
    if post.like_count == Some(0) && bool_value(node.get("like_and_view_counts_disabled")) {
        post.like_count = None;
    }

    Ok(post)
}

fn carousel_children(node: &Value) -> Vec<&Value> {
    if let Some(items) = node.get("carousel_media").and_then(Value::as_array) {
        return items.iter().collect();
    }
    if let Some(edges) = node
        .get("edge_sidecar_to_children")
        .and_then(|children| children.get("edges"))
        .and_then(Value::as_array)
    {
        return edges
            .iter()
            .filter_map(|edge| edge.get("node").or(Some(edge)))
            .collect();
    }
    Vec::new()
}

fn media_item_from_node(node: &Value, id: String, warnings: &mut Vec<String>) -> Option<MediaItem> {
    let images = image_candidates(node);
    let videos = video_candidates(node);
    let has_video = is_video_node(node) || !videos.is_empty();

    if has_video {
        if videos.is_empty() {
            warnings.push(format!(
                "Video rendition for media {id} was not exposed; using its preview image."
            ));
            return MediaItem::new(id, MediaKind::Image, images, None);
        }
        let thumbnail = best_url(&images);
        return MediaItem::new(id, MediaKind::Video, videos, thumbnail);
    }

    if images.is_empty() && !videos.is_empty() {
        return MediaItem::new(id, MediaKind::Video, videos, None);
    }

    MediaItem::new(id, MediaKind::Image, images, None)
}

fn post_type(node: &Value, media: &[MediaItem]) -> PostType {
    if media.len() > 1 {
        return PostType::Carousel;
    }
    if media.first().map(|item| item.kind) == Some(MediaKind::Video) {
        let product_type = string_at(node, "product_type").unwrap_or_default();
        if product_type.eq_ignore_ascii_case("clips")
            || bool_value(node.get("is_reel"))
            || bool_value(node.get("is_clip"))
        {
            PostType::Reel
        } else {
            PostType::Video
        }
    } else {
        PostType::Image
    }
}

fn post_from_open_graph(meta: &super::common::PageMeta, shortcode: &str) -> Option<Post> {
    let image_url = meta.og_image.clone()?;
    let image = MediaCandidate {
        url: image_url,
        width: meta.image_width.unwrap_or(0),
        height: meta.image_height.unwrap_or(0),
    };

    let video = meta.og_video.clone().map(|url| MediaCandidate {
        url,
        width: 0,
        height: 0,
    });

    let (kind, candidates, thumbnail) = if let Some(video) = video {
        (MediaKind::Video, vec![video], Some(image.url.clone()))
    } else {
        (MediaKind::Image, vec![image], None)
    };

    let item = MediaItem::new(shortcode, kind, candidates, thumbnail)?;
    let post_type = if kind == MediaKind::Video {
        PostType::Video
    } else {
        PostType::Image
    };
    let mut post = Post::new(shortcode, post_type, vec![item]);
    post.is_partial = true;
    post.owner = meta
        .title
        .as_deref()
        .and_then(owner_from_title)
        .unwrap_or_else(|| PostAuthor::unknown("unknown"));
    post.warnings.push(
        "Parsed from the public page preview. Carousel items, caption and exact resolution may be missing."
            .into(),
    );
    if meta.og_video.is_some() {
        post.warnings.push(
            "The video URL came from Open Graph and may require a session cookie to download."
                .into(),
        );
    }

    Some(post)
}

fn owner_from_title(title: &str) -> Option<PostAuthor> {
    let start = title.find("(@")? + 2;
    let remainder = &title[start..];
    let end = remainder.find(')')?;
    let username = remainder[..end].trim();
    if username.is_empty() {
        None
    } else {
        Some(PostAuthor::unknown(username))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn post_fixture() -> Value {
        serde_json::json!({
            "items": [{
                "id": "123_456",
                "pk": "456",
                "code": "DgsQ_XeiINd",
                "media_type": 1,
                "taken_at": 1700000000,
                "user": {
                    "pk": "123",
                    "username": "iremkiziltac",
                    "full_name": "Irem Kiziltac",
                    "profile_pic_url": "https://scontent.cdninstagram.com/avatar.jpg"
                },
                "caption": {"text": "A caption"},
                "image_versions2": {"candidates": [
                    {"url": "https://scontent.cdninstagram.com/1080.jpg", "width": 1080, "height": 1350},
                    {"url": "https://scontent.cdninstagram.com/1440.jpg", "width": 1440, "height": 1800}
                ]},
                "like_count": 42,
                "comment_count": 7
            }]
        })
    }

    #[test]
    fn parses_api_post_and_picks_largest_rendition() {
        let post = parse_post_json(&post_fixture(), "DgsQ_XeiINd").unwrap();
        assert_eq!(post.owner.username, "iremkiziltac");
        assert_eq!(post.caption.as_deref(), Some("A caption"));
        assert_eq!(post.like_count, Some(42));
        assert_eq!(post.media.len(), 1);
        assert_eq!(post.media[0].width, 1440);
        assert!(post.media[0].url.ends_with("1440.jpg"));
    }

    #[test]
    fn parses_graphql_carousel() {
        let root = serde_json::json!({
            "data": {
                "shortcode_media": {
                    "id": "1",
                    "shortcode": "DgsQ_XeiINd",
                    "__typename": "XDTGraphSidecar",
                    "display_url": "https://scontent.cdninstagram.com/cover.jpg",
                    "dimensions": {"width": 1080, "height": 1080},
                    "edge_media_to_caption": {"edges": [{"node": {"text": "carousel"}}]},
                    "edge_sidecar_to_children": {"edges": [
                        {"node": {"id": "1", "__typename": "XDTGraphImage", "display_url": "https://scontent.cdninstagram.com/1.jpg", "dimensions": {"width": 1440, "height": 1440}}},
                        {"node": {"id": "2", "__typename": "XDTGraphImage", "display_url": "https://scontent.cdninstagram.com/2.jpg", "dimensions": {"width": 1080, "height": 1080}}}
                    ]},
                    "owner": {"id": "123", "username": "iremkiziltac"}
                }
            }
        });
        let post = parse_post_json(&root, "DgsQ_XeiINd").unwrap();
        assert_eq!(post.post_type, PostType::Carousel);
        assert_eq!(post.media.len(), 2);
        assert_eq!(post.media[0].width, 1440);
    }

    #[test]
    fn falls_back_to_open_graph_post() {
        let html = r#"<html><head>
            <meta property="og:image" content="https://scontent.cdninstagram.com/preview.jpg">
            <meta property="og:title" content="Irem Kiziltac (@iremkiziltac) on Instagram">
        </head></html>"#;
        let post = parse_post_html(html, "DgsQ_XeiINd").unwrap();
        assert_eq!(post.owner.username, "iremkiziltac");
        assert_eq!(
            post.media[0].url,
            "https://scontent.cdninstagram.com/preview.jpg"
        );
        assert!(!post.warnings.is_empty());
    }
}
