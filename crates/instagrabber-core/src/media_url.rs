use url::Url;

use crate::error::{CoreError, Result};

const ALLOWED_HOST_SUFFIXES: &[&str] = &["cdninstagram.com", "fbcdn.net", "instagram.com"];

/// Instagram serves media from several CDN hostnames. Downloads are restricted
/// to those hosts so the IPC surface cannot be used as an SSRF primitive.
pub fn is_allowed_media_host(host: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() || host.parse::<std::net::IpAddr>().is_ok() {
        return false;
    }

    ALLOWED_HOST_SUFFIXES
        .iter()
        .any(|suffix| host == *suffix || host.ends_with(&format!(".{suffix}")))
}

pub fn validate_media_url(input: &str) -> Result<Url> {
    if input.len() > 8192 {
        return Err(CoreError::InvalidInput("media URL is too long".into()));
    }

    let url = Url::parse(input).map_err(|error| {
        CoreError::InvalidInput(format!("invalid media URL ({error}): {input}"))
    })?;

    if url.scheme() != "https" {
        return Err(CoreError::UnsupportedMedia(
            "only HTTPS media URLs are allowed".into(),
        ));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(CoreError::UnsupportedMedia(
            "media URL must not contain credentials".into(),
        ));
    }
    if url.port().is_some() && url.port() != Some(443) {
        return Err(CoreError::UnsupportedMedia(
            "media URL must use port 443".into(),
        ));
    }
    let host = url
        .host_str()
        .ok_or_else(|| CoreError::InvalidInput("media URL has no host".into()))?;
    if !is_allowed_media_host(host) {
        return Err(CoreError::UnsupportedMedia(format!(
            "media host is not an Instagram CDN host: {host}"
        )));
    }

    Ok(url)
}

pub fn extension_from_content_type(content_type: &str) -> &'static str {
    let mime = content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    match mime.as_str() {
        "image/jpeg" | "image/jpg" | "image/pjpeg" => "jpg",
        "image/png" => "png",
        "image/webp" => "webp",
        "image/gif" => "gif",
        "image/heic" => "heic",
        "image/avif" => "avif",
        "video/mp4" => "mp4",
        "video/quicktime" => "mov",
        "video/webm" => "webm",
        _ => "bin",
    }
}

pub fn extension_from_url(url: &str) -> Option<&'static str> {
    let path = Url::parse(url).ok()?.path().to_ascii_lowercase();
    let extension = path.rsplit_once('.')?.1;
    match extension {
        "jpg" | "jpeg" => Some("jpg"),
        "png" => Some("png"),
        "webp" => Some("webp"),
        "gif" => Some("gif"),
        "heic" => Some("heic"),
        "avif" => Some("avif"),
        "mp4" => Some("mp4"),
        "mov" => Some("mov"),
        "webm" => Some("webm"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_instagram_cdn_hosts() {
        assert!(is_allowed_media_host("scontent-lax3-1.cdninstagram.com"));
        assert!(is_allowed_media_host("instagram.fhel1-1.fna.fbcdn.net"));
        assert!(is_allowed_media_host("www.instagram.com"));
        assert!(is_allowed_media_host("INSTAGRAM.COM"));
    }

    #[test]
    fn rejects_lookalike_and_private_hosts() {
        assert!(!is_allowed_media_host("evilcdninstagram.com"));
        assert!(!is_allowed_media_host("instagram.com.evil.example"));
        assert!(!is_allowed_media_host("127.0.0.1"));
        assert!(!is_allowed_media_host("localhost"));
        assert!(!is_allowed_media_host(""));
    }

    #[test]
    fn validates_https_only() {
        assert!(validate_media_url("https://scontent.cdninstagram.com/a.jpg").is_ok());
        assert!(validate_media_url("http://scontent.cdninstagram.com/a.jpg").is_err());
        assert!(validate_media_url("https://example.com/a.jpg").is_err());
        assert!(validate_media_url("https://user:pass@scontent.cdninstagram.com/a.jpg").is_err());
    }

    #[test]
    fn maps_content_types() {
        assert_eq!(
            extension_from_content_type("image/jpeg; charset=utf-8"),
            "jpg"
        );
        assert_eq!(extension_from_content_type("video/mp4"), "mp4");
        assert_eq!(
            extension_from_content_type("application/octet-stream"),
            "bin"
        );
    }
}
