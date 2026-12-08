use serde::{Deserialize, Serialize};

use crate::model::{Post, Profile};

/// A parsed Instagram input. `media_index` is zero-based; Instagram's URL uses
/// a one-based `img_index` query parameter.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum InstagramRef {
    Profile {
        username: String,
    },
    Post {
        shortcode: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        media_index: Option<usize>,
    },
}

impl InstagramRef {
    pub fn canonical_url(&self) -> String {
        match self {
            Self::Profile { username } => format!("https://www.instagram.com/{username}/"),
            Self::Post {
                shortcode,
                media_index,
            } => match media_index {
                Some(index) => {
                    format!(
                        "https://www.instagram.com/p/{shortcode}/?img_index={}",
                        index + 1
                    )
                }
                None => format!("https://www.instagram.com/p/{shortcode}/"),
            },
        }
    }

    pub fn kind(&self) -> &'static str {
        match self {
            Self::Profile { .. } => "profile",
            Self::Post { .. } => "post",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedInput {
    pub input: String,
    pub target: InstagramRef,
    pub canonical_url: String,
}

/// Result of `fetch_target`: either a full profile (with the first page of
/// posts) or one post. Internally tagged so the frontend can switch on `kind`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", content = "data", rename_all = "camelCase")]
pub enum FetchedTarget {
    Profile(Profile),
    Post(Post),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instagram_ref_serializes_camel_case() {
        let post = InstagramRef::Post {
            shortcode: "ABC".into(),
            media_index: Some(2),
        };
        let value = serde_json::to_value(&post).unwrap();
        assert_eq!(value["kind"], "post");
        assert_eq!(value["shortcode"], "ABC");
        assert_eq!(value["mediaIndex"], 2);

        let profile = InstagramRef::Profile {
            username: "user".into(),
        };
        assert_eq!(serde_json::to_value(&profile).unwrap()["kind"], "profile");
    }
}
