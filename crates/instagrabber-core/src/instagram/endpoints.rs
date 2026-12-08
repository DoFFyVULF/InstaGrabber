use url::Url;

fn url_with_query(base: &str, pairs: &[(&str, &str)]) -> String {
    let mut url = Url::parse(base).expect("static endpoint URL must be valid");
    {
        let mut query = url.query_pairs_mut();
        for (key, value) in pairs {
            query.append_pair(key, value);
        }
    }
    url.to_string()
}

pub fn web_profile_info(username: &str) -> String {
    url_with_query(
        "https://www.instagram.com/api/v1/users/web_profile_info/",
        &[("username", username)],
    )
}

pub fn profile_page(username: &str) -> String {
    format!("https://www.instagram.com/{username}/")
}

pub fn profile_embed(username: &str) -> String {
    format!("https://www.instagram.com/{username}/embed/")
}

pub fn post_page(shortcode: &str) -> String {
    format!("https://www.instagram.com/p/{shortcode}/")
}

pub fn post_embed(shortcode: &str) -> String {
    format!("https://www.instagram.com/p/{shortcode}/embed/captioned/")
}

pub fn post_open_graph(shortcode: &str) -> String {
    format!("https://www.instagram.com/p/{shortcode}/?__a=1&__d=dis")
}

pub fn post_oembed(shortcode: &str) -> String {
    url_with_query(
        "https://www.instagram.com/api/v1/oembed/",
        &[("url", &post_page(shortcode))],
    )
}

/// Feed pagination through the private web endpoint. It works anonymously in
/// some regions and reliably with a session cookie; callers fall back to the
/// first page embedded in `web_profile_info`.
pub fn user_feed_by_id(user_id: &str, cursor: Option<&str>, count: u32) -> String {
    let mut pairs = vec![("count", count.to_string())];
    if let Some(cursor) = cursor {
        pairs.push(("max_id", cursor.to_string()));
    }
    let borrowed: Vec<(&str, &str)> = pairs
        .iter()
        .map(|(key, value)| (*key, value.as_str()))
        .collect();
    url_with_query(
        &format!("https://www.instagram.com/api/v1/feed/user/{user_id}/"),
        &borrowed,
    )
}

pub fn user_feed_by_username(username: &str, cursor: Option<&str>, count: u32) -> String {
    let mut pairs = vec![("count", count.to_string())];
    if let Some(cursor) = cursor {
        pairs.push(("max_id", cursor.to_string()));
    }
    let borrowed: Vec<(&str, &str)> = pairs
        .iter()
        .map(|(key, value)| (*key, value.as_str()))
        .collect();
    url_with_query(
        &format!("https://www.instagram.com/api/v1/feed/user/{username}/username/"),
        &borrowed,
    )
}

pub fn profile_referer(username: &str) -> String {
    profile_page(username)
}

pub fn post_referer(shortcode: &str) -> String {
    post_page(shortcode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_endpoints() {
        assert!(web_profile_info("iremkiziltac").contains("username=iremkiziltac"));
        assert!(post_open_graph("DgsQ_XeiINd").contains("__a=1"));
        assert_eq!(
            post_page("DgsQ_XeiINd"),
            "https://www.instagram.com/p/DgsQ_XeiINd/"
        );
        assert!(user_feed_by_id("123", Some("cursor"), 12).contains("max_id=cursor"));
    }
}
