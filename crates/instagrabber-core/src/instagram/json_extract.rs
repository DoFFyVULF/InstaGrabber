use std::sync::LazyLock;

use scraper::{Html, Selector};
use serde_json::Value;

const MAX_SCRIPT_BYTES: usize = 16 * 1024 * 1024;

static SCRIPT_SELECTOR: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("script").expect("static selector"));

/// Depth-first search for the first JSON value matching `predicate`.
pub fn find_first<F>(root: &Value, predicate: F) -> Option<&Value>
where
    F: Fn(&Value) -> bool,
{
    let mut stack = vec![root];
    let mut visited = 0usize;
    while let Some(value) = stack.pop() {
        visited += 1;
        if visited > 250_000 {
            return None;
        }
        if predicate(value) {
            return Some(value);
        }
        match value {
            Value::Object(map) => stack.extend(map.values()),
            Value::Array(items) => stack.extend(items.iter()),
            _ => {}
        }
    }
    None
}

pub fn find_key<'a>(root: &'a Value, key: &str) -> Option<&'a Value> {
    find_first(root, |value| {
        value
            .as_object()
            .map(|object| object.contains_key(key))
            .unwrap_or(false)
    })
    .and_then(|value| value.get(key))
}

pub fn find_key_any<'a>(root: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    find_first(root, |value| {
        value
            .as_object()
            .is_some_and(|object| keys.iter().any(|key| object.contains_key(*key)))
    })
    .and_then(|value| {
        let object = value.as_object()?;
        keys.iter().find_map(|key| object.get(*key))
    })
}

/// Find a profile user object. The `expected` username is matched
/// case-insensitively; profile markers prevent returning a post's `owner`.
pub fn find_user<'a>(root: &'a Value, expected: Option<&str>) -> Option<&'a Value> {
    find_first(root, |value| {
        let Some(object) = value.as_object() else {
            return false;
        };
        let Some(username) = object.get("username").and_then(Value::as_str) else {
            return false;
        };
        if let Some(expected) = expected {
            if !username.eq_ignore_ascii_case(expected) {
                return false;
            }
        }
        object.contains_key("biography")
            || object.contains_key("edge_followed_by")
            || object.contains_key("profile_pic_url_hd")
            || (object.contains_key("full_name")
                && (object.contains_key("is_private") || object.contains_key("is_verified")))
    })
}

/// Find a post node by shortcode, accepting GraphQL (`shortcode`) and mobile
/// API (`code`) shapes.
pub fn find_post<'a>(root: &'a Value, shortcode: &str) -> Option<&'a Value> {
    find_first(root, |value| {
        let Some(object) = value.as_object() else {
            return false;
        };
        let code = object
            .get("shortcode")
            .or_else(|| object.get("code"))
            .and_then(Value::as_str);
        if code != Some(shortcode) {
            return false;
        }
        object.contains_key("display_url")
            || object.contains_key("image_versions2")
            || object.contains_key("edge_sidecar_to_children")
            || object.contains_key("video_url")
            || object.contains_key("video_versions")
            || object.contains_key("thumbnail_src")
    })
}

pub fn find_timeline(root: &Value) -> Option<&Value> {
    let connection = find_key_any(
        root,
        &[
            "xdt_api__v1__feed__user_timeline_graphql_connection",
            "edge_owner_to_timeline_media",
        ],
    )?;

    if connection.get("edges").is_some() {
        Some(connection)
    } else {
        find_key(connection, "edges").map(|_| connection)
    }
}

/// Find JSON that Instagram ships inside JSON *string* fields.
///
/// The profile embed stores its whole grid as a string under `contextJSON`, so
/// a plain tree walk never reaches it. This returns every nested payload that
/// parses, in discovery order, capped so a hostile page cannot exhaust memory.
pub fn nested_json_payloads(root: &Value, limit: usize) -> Vec<Value> {
    let mut output = Vec::new();
    let mut stack: Vec<&Value> = vec![root];
    let mut visited = 0usize;

    while let Some(value) = stack.pop() {
        visited += 1;
        if visited > 400_000 || output.len() >= limit {
            break;
        }
        match value {
            Value::Object(map) => {
                for child in map.values() {
                    if let Value::String(text) = child {
                        if text.len() > 2 && text.len() <= MAX_SCRIPT_BYTES {
                            let head = text.as_bytes()[0];
                            if (head == b'{' || head == b'[') && output.len() < limit {
                                if let Ok(parsed) = serde_json::from_str::<Value>(text) {
                                    output.push(parsed);
                                }
                            }
                        }
                    }
                    stack.push(child);
                }
            }
            Value::Array(items) => stack.extend(items.iter()),
            _ => {}
        }
    }

    output
}

/// Extract JSON payloads from `<script>` tags. Instagram changes its
/// bootstrapping format regularly, so this looks for both `application/json`
/// scripts and the well-known `window.__additionalDataLoaded` /
/// `window._sharedData` markers.
pub fn json_scripts(html: &str, markers: &[&str]) -> Vec<Value> {
    let document = Html::parse_document(html);
    let mut values = Vec::new();

    for script in document.select(&SCRIPT_SELECTOR) {
        let text = script.text().collect::<String>();
        if text.is_empty() || text.len() > MAX_SCRIPT_BYTES {
            continue;
        }

        let type_is_json = script
            .value()
            .attr("type")
            .map(|value| value.contains("json"))
            .unwrap_or(false);
        let has_marker = markers.iter().any(|marker| text.contains(marker));
        if !type_is_json && !has_marker {
            continue;
        }

        parse_script_payloads(&text, &mut values);
        if !values.is_empty() && !has_marker {
            continue;
        }
    }

    values
}

fn parse_script_payloads(text: &str, output: &mut Vec<Value>) {
    if let Some(json) = extract_json_at_first_brace(text) {
        if let Ok(value) = serde_json::from_str::<Value>(json) {
            push_with_nested_context(value, output);
        }
    }

    for marker in [
        "window.__additionalDataLoaded",
        "window._sharedData",
        "__INITIAL_STATE__",
        "contextJSON",
        // ServerJS bootstrapping: `var s=new ServerJS(); s.handle({...})`.
        // The payload here is plain JSON, so it parses like any other script.
        "s.handle(",
    ] {
        let Some(marker_index) = text.find(marker) else {
            continue;
        };
        let remainder = &text[marker_index + marker.len()..];
        if let Some(json) = extract_json_at_first_brace(remainder) {
            if let Ok(value) = serde_json::from_str::<Value>(json) {
                push_with_nested_context(value, output);
            }
        }
    }
}

fn push_with_nested_context(value: Value, output: &mut Vec<Value>) {
    if let Some(inner) = value
        .as_object()
        .and_then(|object| object.get("contextJSON"))
        .and_then(Value::as_str)
    {
        if let Ok(parsed) = serde_json::from_str::<Value>(inner) {
            output.push(parsed);
        }
    }
    output.push(value);
}

/// Return the first balanced `{...}` or `[...]` block in `text`.
pub fn extract_json_at_first_brace(text: &str) -> Option<&str> {
    let start = text.find(['{', '['])?;
    extract_balanced_json(text, start)
}

/// Return a balanced JSON object/array starting at byte index `start`.
/// String literals and escapes are respected.
pub fn extract_balanced_json(text: &str, start: usize) -> Option<&str> {
    let bytes = text.as_bytes();
    let opener = *bytes.get(start)?;
    if opener != b'{' && opener != b'[' {
        return None;
    }
    let closer = if opener == b'{' { b'}' } else { b']' };

    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;

    for (offset, character) in text[start..].char_indices() {
        let byte = character as u32;
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' as u32 {
                escaped = true;
            } else if byte == b'"' as u32 {
                in_string = false;
            }
            continue;
        }

        match byte {
            b if b == b'"' as u32 => in_string = true,
            b if b == opener as u32 => depth += 1,
            b if b == closer as u32 => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    let end = start + offset + character.len_utf8();
                    return text.get(start..end);
                }
            }
            _ => {}
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn finds_nested_users_and_posts() {
        let root = json!({
            "data": {
                "user": {
                    "username": "iremkiziltac",
                    "biography": "hello",
                    "profile_pic_url_hd": "https://cdn.example/a.jpg",
                    "edge_followed_by": {"count": 10}
                }
            }
        });
        let user = find_user(&root, Some("iremkiziltac")).unwrap();
        assert_eq!(user["biography"], "hello");

        let post_root = json!({
            "items": [{
                "code": "DgsQ_XeiINd",
                "image_versions2": {"candidates": []}
            }]
        });
        assert!(find_post(&post_root, "DgsQ_XeiINd").is_some());
    }

    #[test]
    fn extracts_balanced_json_with_strings() {
        let text = r#"window.__additionalDataLoaded('extra', {"text":"a } b","nested":{"x":1}});"#;
        let extracted = extract_json_at_first_brace(text).unwrap();
        assert_eq!(extracted, r#"{"text":"a } b","nested":{"x":1}}"#);
    }

    #[test]
    fn extracts_json_from_scripts() {
        let html = r#"
            <html><body>
              <script type="application/json">{"data":{"user":{"username":"u","biography":"b","edge_followed_by":{"count":1}}}}</script>
            </body></html>
        "#;
        let values = json_scripts(html, &["username"]);
        assert!(!values.is_empty());
        assert!(find_user(&values[0], Some("u")).is_some());
    }

    #[test]
    fn finds_payloads_nested_inside_strings() {
        let root = json!({
            "require": [[
                "PolarisEmbedSimple",
                "init",
                [],
                [{ "contextJSON": "{\"context\":{\"username\":\"nasa\",\"graphql_media\":[]}}" }]
            ]]
        });
        let payloads = nested_json_payloads(&root, 8);
        assert_eq!(payloads.len(), 1);
        assert_eq!(payloads[0]["context"]["username"], "nasa");
    }

    #[test]
    fn nested_payloads_ignore_plain_strings() {
        let root = json!({ "a": "hello", "b": "{\"x\":1}" });
        let payloads = nested_json_payloads(&root, 8);
        assert_eq!(payloads.len(), 1);
        assert_eq!(payloads[0]["x"], 1);
    }
}
