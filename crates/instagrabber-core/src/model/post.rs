use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::model::{MediaItem, MediaKind};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PostType {
    Image,
    Video,
    Carousel,
    Reel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostAuthor {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub username: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
}

impl PostAuthor {
    pub fn unknown(username: impl Into<String>) -> Self {
        Self {
            id: String::new(),
            username: username.into(),
            full_name: None,
            avatar_url: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Post {
    pub id: String,
    pub shortcode: String,
    pub permalink: String,
    pub post_type: PostType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taken_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub like_count: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment_count: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view_count: Option<u64>,
    pub owner: PostAuthor,
    /// One entry for a single photo/video, several entries for a carousel.
    /// Each entry already points at its highest-resolution rendition.
    pub media: Vec<MediaItem>,
    /// Grid/preview URL. For carousels this is the first item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    #[serde(default)]
    pub is_pinned: bool,
    /// True when only a reduced public preview was available.
    #[serde(default)]
    pub is_partial: bool,
    /// Non-fatal parser warnings, for example "metadata came from Open Graph".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

impl Post {
    pub fn new(shortcode: impl Into<String>, post_type: PostType, media: Vec<MediaItem>) -> Self {
        let shortcode = shortcode.into();
        let thumbnail_url = media
            .iter()
            .find(|item| item.kind == MediaKind::Image)
            .map(|item| {
                item.thumbnail_url
                    .clone()
                    .unwrap_or_else(|| item.url.clone())
            })
            .or_else(|| media.first().and_then(|item| item.thumbnail_url.clone()))
            .or_else(|| media.first().map(|item| item.url.clone()));

        Self {
            id: shortcode.clone(),
            permalink: format!("https://www.instagram.com/p/{shortcode}/"),
            shortcode,
            post_type,
            caption: None,
            taken_at: None,
            like_count: None,
            comment_count: None,
            view_count: None,
            owner: PostAuthor::unknown("unknown"),
            media,
            thumbnail_url,
            is_pinned: false,
            is_partial: false,
            warnings: Vec::new(),
        }
    }

    pub fn primary_media(&self) -> Option<&MediaItem> {
        self.media.first()
    }

    pub fn item_count(&self) -> usize {
        self.media.len()
    }

    pub fn refresh_thumbnail(&mut self) {
        self.thumbnail_url = self
            .media
            .iter()
            .find(|item| item.kind == MediaKind::Image)
            .map(|item| {
                item.thumbnail_url
                    .clone()
                    .unwrap_or_else(|| item.url.clone())
            })
            .or_else(|| {
                self.media
                    .first()
                    .and_then(|item| item.thumbnail_url.clone())
            })
            .or_else(|| self.media.first().map(|item| item.url.clone()));
    }
}
