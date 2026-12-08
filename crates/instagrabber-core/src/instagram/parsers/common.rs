use std::sync::LazyLock;

use chrono::{DateTime, Utc};
use regex::Regex;
use scraper::{Html, Selector};
use serde_json::Value;
use url::Url;

use crate::model::MediaCandidate;

static META_SELECTOR: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("meta").expect("static selector"));
static CANONICAL_SELECTOR: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("link[rel=\"canonical\"]").expect("static selector"));
static TITLE_SELECTOR: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("title").expect("static selector"));

static FOLLOWERS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(\d[\d., ]*)\s*([kmb])?\s+followers?").expect("valid regex"));
static FOLLOWING_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(\d[\d., ]*)\s*([kmb])?\s+following").expect("valid regex"));
static POSTS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(\d[\d., ]*)\s*([kmb])?\s+posts?").expect("valid regex"));

pub fn get<'a>(value: &'a Value, path: &[&str]) -> Option<&'a Value> {
    let mut current = value;
    for key in path {
        current = current.get(*key)?;
    }
    Some(current)
}

pub fn string_value(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(text) => {
            let text = text.trim();
            if text.is_empty() {
                None
            } else {
                Some(text.to_string())
            }
        }
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(boolean) => Some(boolean.to_string()),
        _ => None,
    }
}

pub fn string_at(value: &Value, key: &str) -> Option<String> {
    string_value(value.get(key))
}

pub fn u64_value(value: Option<&Value>) -> Option<u64> {
    match value? {
        Value::Number(number) => {
            if let Some(value) = number.as_u64() {
                Some(value)
            } else if let Some(value) = number.as_i64() {
                (value >= 0).then_some(value as u64)
            } else {
                let value = number.as_f64()?;
                (value.is_finite() && value >= 0.0).then_some(value.round() as u64)
            }
        }
        Value::String(text) => {
            let cleaned: String = text.chars().filter(|character| *character != ',').collect();
            let value: f64 = cleaned.trim().parse().ok()?;
            (value.is_finite() && value >= 0.0).then_some(value.round() as u64)
        }
        _ => None,
    }
}

pub fn u64_at(value: &Value, key: &str) -> Option<u64> {
    u64_value(value.get(key))
}

pub fn nested_u64(value: &Value, path: &[&str]) -> Option<u64> {
    u64_value(get(value, path))
}

pub fn u32_value(value: Option<&Value>) -> Option<u32> {
    u64_value(value).and_then(|value| u32::try_from(value).ok())
}

pub fn bool_value(value: Option<&Value>) -> bool {
    match value {
        Some(Value::Bool(value)) => *value,
        Some(Value::Number(value)) => value.as_i64().map(|value| value != 0).unwrap_or(false),
        Some(Value::String(value)) => value.eq_ignore_ascii_case("true") || value == "1",
        _ => false,
    }
}

pub fn value_to_string(value: &Value) -> Option<String> {
    string_value(Some(value))
}

pub fn timestamp(value: Option<&Value>) -> Option<DateTime<Utc>> {
    let value = value?;
    let raw = if let Some(seconds) = value.as_i64() {
        seconds
    } else if let Some(seconds) = value.as_u64() {
        i64::try_from(seconds).ok()?
    } else if let Some(seconds) = value.as_f64() {
        seconds as i64
    } else {
        value.as_str()?.trim().parse::<i64>().ok()?
    };

    let seconds = if raw > 10_000_000_000 {
        raw / 1000
    } else {
        raw
    };
    DateTime::<Utc>::from_timestamp(seconds, 0)
}

pub fn dimensions(node: &Value) -> (u32, u32) {
    let width = nested_u64(node, &["dimensions", "width"])
        .or_else(|| u64_at(node, "original_width"))
        .or_else(|| u64_at(node, "width"));
    let height = nested_u64(node, &["dimensions", "height"])
        .or_else(|| u64_at(node, "original_height"))
        .or_else(|| u64_at(node, "height"));

    (
        width
            .and_then(|value| u32::try_from(value).ok())
            .unwrap_or(0),
        height
            .and_then(|value| u32::try_from(value).ok())
            .unwrap_or(0),
    )
}

pub fn normalize_media_url(raw: &str) -> Option<String> {
    let raw = raw.trim().replace("&amp;", "&");
    if raw.is_empty() {
        return None;
    }
    let url = if let Some(rest) = raw.strip_prefix("//") {
        format!("https://{rest}")
    } else if let Some(rest) = raw.strip_prefix("http://") {
        format!("https://{rest}")
    } else if raw.starts_with("https://") {
        raw
    } else {
        return None;
    };

    Url::parse(&url).ok().map(|url| url.to_string())
}

fn candidate_from(
    object: &Value,
    url_key: &str,
    width_key: &str,
    height_key: &str,
) -> Option<MediaCandidate> {
    let url = object
        .get(url_key)
        .and_then(Value::as_str)
        .and_then(normalize_media_url)?;
    let width = u64_at(object, width_key)
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or(0);
    let height = u64_at(object, height_key)
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or(0);
    Some(MediaCandidate { url, width, height })
}

fn candidates_from_array(
    node: &Value,
    path: &[&str],
    url_key: &str,
    width_key: &str,
    height_key: &str,
) -> Vec<MediaCandidate> {
    get(node, path)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| candidate_from(item, url_key, width_key, height_key))
                .collect()
        })
        .unwrap_or_default()
}

pub fn image_candidates(node: &Value) -> Vec<MediaCandidate> {
    let mut candidates = Vec::new();

    candidates.extend(candidates_from_array(
        node,
        &["image_versions2", "candidates"],
        "url",
        "width",
        "height",
    ));
    candidates.extend(candidates_from_array(
        node,
        &["image_versions2", "additional_candidates"],
        "url",
        "width",
        "height",
    ));
    candidates.extend(candidates_from_array(
        node,
        &["display_resources"],
        "src",
        "config_width",
        "config_height",
    ));
    candidates.extend(candidates_from_array(
        node,
        &["thumbnail_resources"],
        "src",
        "config_width",
        "config_height",
    ));

    let (width, height) = dimensions(node);
    for key in [
        "display_url",
        "thumbnail_src",
        "thumbnail_url",
        "profile_pic_url_hd",
    ] {
        if let Some(url) = node
            .get(key)
            .and_then(Value::as_str)
            .and_then(normalize_media_url)
        {
            candidates.push(MediaCandidate { url, width, height });
        }
    }

    if let Some(first_frame) = get(
        node,
        &["image_versions2", "additional_candidates", "first_frame"],
    )
    .and_then(Value::as_str)
    .and_then(normalize_media_url)
    {
        candidates.push(MediaCandidate {
            url: first_frame,
            width,
            height,
        });
    }

    candidates
}

pub fn video_candidates(node: &Value) -> Vec<MediaCandidate> {
    let mut candidates = candidates_from_array(node, &["video_versions"], "url", "width", "height");

    let (width, height) = dimensions(node);
    for key in ["video_url", "playable_url", "playable_url_dash"] {
        if let Some(url) = node
            .get(key)
            .and_then(Value::as_str)
            .and_then(normalize_media_url)
        {
            if !url.contains(".mpd") {
                candidates.push(MediaCandidate { url, width, height });
            }
        }
    }

    candidates
}

pub fn best_url(candidates: &[MediaCandidate]) -> Option<String> {
    candidates
        .iter()
        .max_by_key(|candidate| (candidate.area(), candidate.width, candidate.height))
        .map(|candidate| candidate.url.clone())
}

pub fn is_video_node(node: &Value) -> bool {
    let media_type = u64_at(node, "media_type");
    if media_type == Some(2) {
        return true;
    }
    if bool_value(node.get("is_video")) {
        return true;
    }
    if let Some(typename) = node.get("__typename").and_then(Value::as_str) {
        if typename.to_ascii_lowercase().contains("video") {
            return true;
        }
    }
    get(node, &["video_versions"])
        .and_then(Value::as_array)
        .is_some_and(|versions| !versions.is_empty())
        || node.get("video_url").and_then(Value::as_str).is_some()
}

pub fn has_children(node: &Value) -> bool {
    get(node, &["edge_sidecar_to_children", "edges"])
        .and_then(Value::as_array)
        .is_some_and(|children| !children.is_empty())
        || get(node, &["carousel_media"])
            .and_then(Value::as_array)
            .is_some_and(|children| !children.is_empty())
}

pub fn caption_text(node: &Value) -> Option<String> {
    string_at(node, "caption")
        .or_else(|| string_value(get(node, &["caption", "text"])))
        .or_else(|| {
            get(node, &["edge_media_to_caption", "edges"])
                .and_then(Value::as_array)
                .and_then(|edges| edges.first())
                .and_then(|edge| get(edge, &["node", "text"]))
                .and_then(|value| string_value(Some(value)))
        })
}

pub fn shortcode(node: &Value) -> Option<String> {
    string_at(node, "shortcode").or_else(|| string_at(node, "code"))
}

pub fn node_id(node: &Value) -> Option<String> {
    string_at(node, "id").or_else(|| string_at(node, "pk"))
}

pub fn owner_value(node: &Value) -> Option<&Value> {
    node.get("owner")
        .or_else(|| node.get("user"))
        .or_else(|| node.get("owner_user"))
}

pub fn parse_author_object(author: &Value) -> Option<crate::model::PostAuthor> {
    let username = string_at(author, "username")?;
    Some(crate::model::PostAuthor {
        id: node_id(author).unwrap_or_default(),
        username,
        full_name: string_at(author, "full_name"),
        avatar_url: string_at(author, "profile_pic_url_hd")
            .or_else(|| string_at(author, "profile_pic_url"))
            .and_then(|url| normalize_media_url(&url)),
    })
}

pub fn parse_owner(node: &Value) -> Option<crate::model::PostAuthor> {
    owner_value(node).and_then(parse_author_object)
}

pub fn like_count(node: &Value) -> Option<u64> {
    nested_u64(node, &["like_count"])
        .or_else(|| nested_u64(node, &["edge_media_preview_like", "count"]))
        .or_else(|| nested_u64(node, &["edge_liked_by", "count"]))
}

pub fn comment_count(node: &Value) -> Option<u64> {
    nested_u64(node, &["comment_count"])
        .or_else(|| nested_u64(node, &["edge_media_to_comment", "count"]))
        .or_else(|| nested_u64(node, &["edge_media_to_parent_comment", "count"]))
}

pub fn view_count(node: &Value) -> Option<u64> {
    nested_u64(node, &["view_count"])
        .or_else(|| nested_u64(node, &["play_count"]))
        .or_else(|| nested_u64(node, &["video_view_count"]))
        .or_else(|| nested_u64(node, &["video_play_count"]))
}

pub fn is_pinned(node: &Value) -> bool {
    bool_value(node.get("is_pinned"))
        || bool_value(node.get("pinned"))
        || get(node, &["pinned_for_users"])
            .and_then(Value::as_array)
            .is_some_and(|users| !users.is_empty())
}

#[derive(Debug, Default, Clone)]
pub struct PageMeta {
    pub title: Option<String>,
    pub description: Option<String>,
    pub og_image: Option<String>,
    pub og_video: Option<String>,
    pub image_width: Option<u32>,
    pub image_height: Option<u32>,
    pub canonical: Option<String>,
}

pub fn parse_page_meta(html: &str) -> PageMeta {
    let document = Html::parse_document(html);
    let mut meta = PageMeta::default();
    let mut description = None;
    let mut og_description = None;
    let mut og_title = None;
    let mut og_image = None;
    let mut og_image_secure = None;
    let mut og_video = None;
    let mut og_video_secure = None;

    for element in document.select(&META_SELECTOR) {
        let key = element
            .value()
            .attr("property")
            .or_else(|| element.value().attr("name"))
            .map(|value| value.to_ascii_lowercase());
        let content = element.value().attr("content").map(str::trim);
        let Some(content) = content.filter(|content| !content.is_empty()) else {
            continue;
        };

        match key.as_deref() {
            Some("og:image") => og_image = Some(content.to_string()),
            Some("og:image:secure_url") => og_image_secure = Some(content.to_string()),
            Some("og:video") | Some("og:video:url") => og_video = Some(content.to_string()),
            Some("og:video:secure_url") => og_video_secure = Some(content.to_string()),
            Some("og:image:width") => meta.image_width = content.parse().ok(),
            Some("og:image:height") => meta.image_height = content.parse().ok(),
            Some("description") => description = Some(content.to_string()),
            Some("og:description") => og_description = Some(content.to_string()),
            Some("og:title") | Some("twitter:title") => og_title = Some(content.to_string()),
            _ => {}
        }
    }

    let title = og_title.or_else(|| {
        document
            .select(&TITLE_SELECTOR)
            .next()
            .map(|element| element.text().collect::<String>().trim().to_string())
    });

    meta.title = title;
    meta.description = og_description.or(description);
    meta.og_image = og_image_secure
        .or(og_image)
        .and_then(|url| normalize_media_url(&url));
    meta.og_video = og_video_secure
        .or(og_video)
        .and_then(|url| normalize_media_url(&url));
    meta.canonical = document
        .select(&CANONICAL_SELECTOR)
        .next()
        .and_then(|element| element.value().attr("href"))
        .map(str::to_string);

    meta
}

pub fn compact_count(raw: &str, suffix: Option<&str>) -> Option<u64> {
    let cleaned: String = raw
        .chars()
        .filter(|character| *character != ',' && *character != ' ')
        .collect();
    let value: f64 = cleaned.parse().ok()?;
    let multiplier = match suffix.unwrap_or_default().to_ascii_lowercase().as_str() {
        "k" => 1_000.0,
        "m" => 1_000_000.0,
        "b" => 1_000_000_000.0,
        _ => 1.0,
    };
    let value = (value * multiplier).round();
    (value.is_finite() && value >= 0.0).then_some(value as u64)
}

pub fn parse_description_counts(description: &str) -> (Option<u64>, Option<u64>, Option<u64>) {
    let followers = FOLLOWERS_RE.captures(description).and_then(|captures| {
        compact_count(&captures[1], captures.get(2).map(|value| value.as_str()))
    });
    let following = FOLLOWING_RE.captures(description).and_then(|captures| {
        compact_count(&captures[1], captures.get(2).map(|value| value.as_str()))
    });
    let posts = POSTS_RE.captures(description).and_then(|captures| {
        compact_count(&captures[1], captures.get(2).map(|value| value.as_str()))
    });
    (followers, following, posts)
}

pub fn full_name_from_title(title: &str) -> Option<String> {
    let title = title.trim();
    if title.is_empty() {
        return None;
    }
    let name = title
        .split(" (@")
        .next()
        .unwrap_or(title)
        .split(" • Instagram")
        .next()
        .unwrap_or(title)
        .trim();
    // Titles come in three shapes: `Name (@handle) • …`, `(@handle) • …` when
    // the account has no display name, and `Name • …` for pages.
    if name.is_empty() || name.starts_with('@') || name.starts_with('(') {
        None
    } else {
        Some(name.to_string())
    }
}

pub fn username_from_author_url(url: &str) -> Option<String> {
    let url = Url::parse(url).ok()?;
    url.path_segments()?
        .find(|segment| !segment.is_empty())
        .map(str::to_string)
}

pub fn source_username_from_canonical(url: Option<&str>) -> Option<String> {
    let url = url?;
    username_from_author_url(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_compact_counts() {
        assert_eq!(compact_count("1.2", Some("M")), Some(1_200_000));
        assert_eq!(compact_count("12,345", None), Some(12_345));
        assert_eq!(compact_count("4", Some("K")), Some(4_000));
    }

    #[test]
    fn parses_counts_from_og_description() {
        let (followers, following, posts) = parse_description_counts(
            "1.2M Followers, 321 Following, 4,567 Posts - See Instagram photos and videos from Name (@user)",
        );
        assert_eq!(followers, Some(1_200_000));
        assert_eq!(following, Some(321));
        assert_eq!(posts, Some(4_567));
    }

    #[test]
    fn parses_open_graph_meta() {
        let html = r#"
            <html><head>
              <meta property="og:image" content="https://scontent.cdninstagram.com/a.jpg">
              <meta property="og:title" content="Irem Kiziltac (@iremkiziltac) • Instagram photos and videos">
              <meta property="og:description" content="1.2M Followers, 321 Following">
            </head></html>
        "#;
        let meta = parse_page_meta(html);
        assert_eq!(
            meta.og_image.as_deref(),
            Some("https://scontent.cdninstagram.com/a.jpg")
        );
        assert_eq!(
            meta.title.as_deref(),
            Some("Irem Kiziltac (@iremkiziltac) • Instagram photos and videos")
        );
        assert_eq!(
            full_name_from_title(meta.title.as_deref().unwrap()).as_deref(),
            Some("Irem Kiziltac")
        );
    }

    #[test]
    fn chooses_largest_media_candidate() {
        let node = serde_json::json!({
            "dimensions": {"width": 1080, "height": 1080},
            "display_url": "https://scontent.cdninstagram.com/small.jpg",
            "image_versions2": {"candidates": [
                {"url": "https://scontent.cdninstagram.com/big.jpg", "width": 1440, "height": 1440},
                {"url": "https://scontent.cdninstagram.com/mid.jpg", "width": 1080, "height": 1080}
            ]}
        });
        let candidates = image_candidates(&node);
        assert_eq!(
            best_url(&candidates).as_deref(),
            Some("https://scontent.cdninstagram.com/big.jpg")
        );
    }
}
