use std::path::{Path, PathBuf};

use uuid::Uuid;

/// Make a value safe to use as one filename/path component. Unicode letters
/// are kept, everything that could escape a directory is replaced.
pub fn sanitize_component(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut previous_was_separator = false;

    for character in input.trim().chars() {
        let replacement = if character.is_control()
            || character.is_whitespace()
            || matches!(
                character,
                '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'
            ) {
            '_'
        } else {
            character
        };

        if replacement == '_' {
            if previous_was_separator {
                continue;
            }
            previous_was_separator = true;
        } else {
            previous_was_separator = false;
        }
        output.push(replacement);
    }

    let output = output.trim_matches([' ', '.', '_']);
    let output: String = output.chars().take(80).collect();
    if output.is_empty() || output == "." || output == ".." {
        "instagram".to_string()
    } else {
        output
    }
}

/// Build the human-friendly part of the filename.
pub fn file_stem(
    username: Option<&str>,
    shortcode: Option<&str>,
    index: usize,
    total_in_post: usize,
) -> String {
    let mut parts = Vec::new();
    if let Some(username) = username.filter(|value| !value.is_empty()) {
        parts.push(sanitize_component(username));
    }
    if let Some(shortcode) = shortcode.filter(|value| !value.is_empty()) {
        parts.push(sanitize_component(shortcode));
    }
    if parts.is_empty() {
        parts.push("instagram".to_string());
    }

    let mut stem = parts.join("_");
    if total_in_post > 1 {
        stem.push_str(&format!("_{:02}", index.saturating_add(1)));
    }
    stem.chars().take(140).collect()
}

pub async fn unique_path(directory: &Path, stem: &str, extension: &str) -> PathBuf {
    for counter in 0..1_000u32 {
        let filename = if counter == 0 {
            format!("{stem}.{extension}")
        } else {
            format!("{stem} ({counter}).{extension}")
        };
        let candidate = directory.join(filename);
        match tokio::fs::try_exists(&candidate).await {
            Ok(false) => return candidate,
            Ok(true) => continue,
            Err(_) => return candidate,
        }
    }

    directory.join(format!("{stem}-{}.{}", Uuid::new_v4().simple(), extension))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_path_components() {
        assert_eq!(sanitize_component("../../evil"), "evil");
        assert_eq!(sanitize_component("a/b\\c:d*e?f"), "a_b_c_d_e_f");
        assert_eq!(sanitize_component("  ..  "), "instagram");
        assert_eq!(sanitize_component("Ирем Кызылтач"), "Ирем_Кызылтач");
    }

    #[test]
    fn builds_file_stems() {
        assert_eq!(file_stem(Some("user"), Some("ABC123"), 0, 1), "user_ABC123");
        assert_eq!(
            file_stem(Some("user"), Some("ABC123"), 2, 4),
            "user_ABC123_03"
        );
    }
}
