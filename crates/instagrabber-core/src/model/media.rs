use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum MediaKind {
    Image,
    Video,
}

impl MediaKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Image => "image",
            Self::Video => "video",
        }
    }
}

/// One downloadable rendition. Instagram usually exposes several sizes for the
/// same asset; the UI and download engine always use the largest one.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MediaCandidate {
    pub url: String,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
}

impl MediaCandidate {
    pub fn area(&self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaItem {
    /// Stable media id. Instagram sometimes omits it, so the parser creates a
    /// deterministic id from the shortcode and carousel index.
    pub id: String,
    pub kind: MediaKind,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
    /// Best downloadable URL: highest-resolution image or highest-bitrate video.
    pub url: String,
    /// All known renditions, sorted by area descending.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub candidates: Vec<MediaCandidate>,
    /// Poster image for a video. `None` for images.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
}

impl MediaItem {
    pub fn new(
        id: impl Into<String>,
        kind: MediaKind,
        mut candidates: Vec<MediaCandidate>,
        thumbnail_url: Option<String>,
    ) -> Option<Self> {
        candidates.retain(|candidate| !candidate.url.trim().is_empty());
        candidates.sort_by(|a, b| {
            b.area()
                .cmp(&a.area())
                .then_with(|| b.width.cmp(&a.width))
                .then_with(|| b.height.cmp(&a.height))
        });
        candidates.dedup_by(|a, b| a.url == b.url);

        let best = candidates.first()?.clone();
        let (width, height) = if best.width == 0 && best.height == 0 {
            (0, 0)
        } else {
            (best.width, best.height)
        };

        Some(Self {
            id: id.into(),
            kind,
            width,
            height,
            url: best.url,
            candidates,
            thumbnail_url,
        })
    }

    /// Index of the best candidate, useful for debugging quality selection.
    pub fn best_candidate_index(&self) -> Option<usize> {
        self.candidates
            .iter()
            .position(|candidate| candidate.url == self.url)
    }
}
