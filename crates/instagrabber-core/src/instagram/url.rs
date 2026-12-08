use url::Url;

use crate::error::{CoreError, Result};
use crate::model::InstagramRef;

const RESERVED_PROFILE_PATHS: &[&str] = &[
    "about",
    "accounts",
    "api",
    "challenge",
    "developer",
    "directory",
    "emails",
    "explore",
    "legal",
    "lite",
    "oauth",
    "privacy",
    "reels",
    "session",
    "sessions",
    "share",
    "stories",
    "terms",
    "web",
];

/// Parse anything a user may paste: a profile URL, a post/reel URL, `@user`, a
/// bare username or a bare shortcode-like post URL. `img_index` is converted to
/// a zero-based index.
pub fn parse_input(input: &str) -> Result<InstagramRef> {
    let input = input.trim().trim_matches(['<', '>']);
    if input.is_empty() {
        return Err(CoreError::InvalidInput(
            "paste an Instagram link or @username".into(),
        ));
    }

    if let Some(username) = input.strip_prefix('@') {
        let username = validate_username(username)?;
        return Ok(InstagramRef::Profile { username });
    }

    if !input.contains("://") {
        if input.starts_with("instagram.com/")
            || input.starts_with("www.instagram.com/")
            || input.starts_with("instagr.am/")
        {
            return parse_url(&Url::parse(&format!("https://{input}")).map_err(|error| {
                CoreError::InvalidInput(format!("invalid Instagram URL: {error}"))
            })?);
        }

        if input.contains('/') || input.contains('?') {
            return parse_url(
                &Url::parse(&format!("https://www.instagram.com/{input}")).map_err(|error| {
                    CoreError::InvalidInput(format!("invalid Instagram URL: {error}"))
                })?,
            );
        }

        let username = validate_username(input)?;
        return Ok(InstagramRef::Profile { username });
    }

    let url = Url::parse(input)
        .map_err(|error| CoreError::InvalidInput(format!("invalid URL: {error}")))?;
    parse_url(&url)
}

fn parse_url(url: &Url) -> Result<InstagramRef> {
    match url.scheme() {
        "http" | "https" => {}
        other => {
            return Err(CoreError::UnsupportedUrl(format!(
                "unsupported URL scheme: {other}"
            )))
        }
    }

    let host = url
        .host_str()
        .ok_or_else(|| CoreError::InvalidInput("URL has no host".into()))?
        .to_ascii_lowercase();
    if !is_instagram_host(&host) {
        return Err(CoreError::UnsupportedUrl(format!(
            "not an Instagram host: {host}"
        )));
    }

    let segments: Vec<&str> = url
        .path_segments()
        .map(|segments| segments.filter(|segment| !segment.is_empty()).collect())
        .unwrap_or_default();

    if segments.is_empty() {
        return Err(CoreError::InvalidInput(
            "URL has no username or shortcode".into(),
        ));
    }

    let media_index = parse_media_index(url);

    match segments.as_slice() {
        ["stories", ..] | ["highlights", ..] => Err(CoreError::UnsupportedUrl(
            "stories and highlights are not supported yet".into(),
        )),
        ["share", ..] => Err(CoreError::UnsupportedUrl(
            "Instagram share links are not supported; open the post and copy its direct URL".into(),
        )),
        [first, shortcode, ..] if matches!(*first, "p" | "reel" | "reels" | "tv") => {
            let shortcode = validate_shortcode(shortcode)?;
            Ok(InstagramRef::Post {
                shortcode,
                media_index,
            })
        }
        [username, media_type, shortcode, ..]
            if matches!(*media_type, "p" | "reel" | "reels" | "tv") =>
        {
            let _ = validate_username(username)?;
            let shortcode = validate_shortcode(shortcode)?;
            Ok(InstagramRef::Post {
                shortcode,
                media_index,
            })
        }
        [username] => {
            let username = validate_username(username)?;
            if RESERVED_PROFILE_PATHS.contains(&username.to_ascii_lowercase().as_str()) {
                return Err(CoreError::UnsupportedUrl(format!(
                    "Instagram section /{username}/ is not supported"
                )));
            }
            Ok(InstagramRef::Profile { username })
        }
        [username, extra, ..] => Err(CoreError::UnsupportedUrl(format!(
            "unsupported Instagram URL path: /{username}/{extra}/"
        ))),
        _ => Err(CoreError::UnsupportedUrl(url.to_string())),
    }
}

fn is_instagram_host(host: &str) -> bool {
    let host = host.trim_end_matches('.');
    host == "instagram.com"
        || host.ends_with(".instagram.com")
        || host == "instagr.am"
        || host.ends_with(".instagr.am")
}

fn parse_media_index(url: &Url) -> Option<usize> {
    url.query_pairs()
        .find(|(key, _)| key == "img_index")
        .and_then(|(_, value)| value.parse::<usize>().ok())
        .and_then(|value| value.checked_sub(1))
}

fn validate_username(raw: &str) -> Result<String> {
    let username = raw.trim().trim_start_matches('@').trim_matches('/');
    let valid = !username.is_empty()
        && username.len() <= 30
        && username
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '_'))
        && !username.starts_with('.')
        && !username.ends_with('.');

    if valid {
        Ok(username.to_string())
    } else {
        Err(CoreError::InvalidInput(format!(
            "invalid Instagram username: {raw}"
        )))
    }
}

pub fn parse_shortcode(raw: &str) -> Result<String> {
    validate_shortcode(raw.trim().trim_matches('/'))
}

fn validate_shortcode(raw: &str) -> Result<String> {
    let valid = (5..=64).contains(&raw.len())
        && raw
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'));
    if valid {
        Ok(raw.to_string())
    } else {
        Err(CoreError::InvalidInput(format!(
            "invalid Instagram shortcode: {raw}"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_profile_urls() {
        assert_eq!(
            parse_input("https://www.instagram.com/iremkiziltac/").unwrap(),
            InstagramRef::Profile {
                username: "iremkiziltac".into()
            }
        );
        assert_eq!(
            parse_input("instagram.com/iremkiziltac?hl=en").unwrap(),
            InstagramRef::Profile {
                username: "iremkiziltac".into()
            }
        );
        assert_eq!(
            parse_input("@senior-fullstack".replace('-', "_").as_str()).unwrap(),
            InstagramRef::Profile {
                username: "senior_fullstack".into()
            }
        );
        assert_eq!(
            parse_input("iremkiziltac").unwrap(),
            InstagramRef::Profile {
                username: "iremkiziltac".into()
            }
        );
    }

    #[test]
    fn parses_post_urls_and_image_index() {
        assert_eq!(
            parse_input("https://www.instagram.com/p/DgsQ_XeiINd/?img_index=1").unwrap(),
            InstagramRef::Post {
                shortcode: "DgsQ_XeiINd".into(),
                media_index: Some(0),
            }
        );
        assert_eq!(
            parse_input("https://www.instagram.com/reel/DgsQ_XeiINd/").unwrap(),
            InstagramRef::Post {
                shortcode: "DgsQ_XeiINd".into(),
                media_index: None,
            }
        );
        assert_eq!(
            parse_input("https://www.instagram.com/iremkiziltac/p/DgsQ_XeiINd/").unwrap(),
            InstagramRef::Post {
                shortcode: "DgsQ_XeiINd".into(),
                media_index: None,
            }
        );
    }

    #[test]
    fn rejects_foreign_hosts_and_unsupported_paths() {
        assert!(parse_input("https://example.com/iremkiziltac/").is_err());
        assert!(parse_input("https://www.instagram.com/stories/iremkiziltac/123/").is_err());
        assert!(parse_input("https://www.instagram.com/share/abc/").is_err());
        assert!(parse_input("ftp://www.instagram.com/user/").is_err());
    }

    #[test]
    fn rejects_invalid_usernames() {
        assert!(parse_input("@bad name").is_err());
        assert!(parse_input("@.hidden").is_err());
        assert!(parse_input("").is_err());
    }

    #[test]
    fn canonical_url_is_stable() {
        let target = parse_input("https://www.instagram.com/p/DgsQ_XeiINd/?img_index=2").unwrap();
        assert_eq!(
            target.canonical_url(),
            "https://www.instagram.com/p/DgsQ_XeiINd/?img_index=2"
        );
    }
}
