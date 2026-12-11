//! Common Utility Functions
//!
//! This module provides various utility functions used across the application.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::{Engine as _, engine::general_purpose};
use chrono::{DateTime, Utc};
use mime_guess::from_path;
use walkdir::WalkDir;

/// Generate a cryptographically secure random string
pub fn generate_random_string(length: usize) -> String {
    use rand::Rng;
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut rng = rand::thread_rng();
    (0..length)
        .map(|_| {
            let idx = rng.gen_range(0..CHARSET.len());
            CHARSET[idx] as char
        })
        .collect()
}

/// Generate a secure token for API keys, etc.
pub fn generate_token(prefix: &str, length: usize) -> String {
    format!("{}_{}", prefix, generate_random_string(length))
}

/// Hash a string using SHA-256
pub fn sha256_hash(input: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

/// Hash a string using SHA-256 with a salt
pub fn sha256_hash_with_salt(input: &str, salt: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hasher.update(salt.as_bytes());
    hex::encode(hasher.finalize())
}

/// Encode bytes as base64 URL-safe
pub fn base64_encode(input: &[u8]) -> String {
    general_purpose::URL_SAFE_NO_PAD.encode(input)
}

/// Decode base64 URL-safe string
pub fn base64_decode(input: &str) -> Result<Vec<u8>, base64::DecodeError> {
    general_purpose::URL_SAFE_NO_PAD.decode(input)
}

/// Get current timestamp in seconds since epoch
pub fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/// Get current timestamp in milliseconds since epoch
pub fn current_timestamp_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

/// Get current timestamp as ISO 8601 string
pub fn current_timestamp_iso() -> String {
    Utc::now().to_rfc3339()
}

/// Parse ISO 8601 timestamp string
pub fn parse_timestamp_iso(s: &str) -> Result<DateTime<Utc>, chrono::ParseError> {
    DateTime::parse_from_rfc3339(s).map(|dt| dt.with_timezone(&Utc))
}

/// Format duration as human-readable string
pub fn format_duration(duration: Duration) -> String {
    let secs = duration.as_secs();
    if secs < 60 {
        format!("{}s", secs)
    } else if secs < 3600 {
        format!("{}m {}s", secs / 60, secs % 60)
    } else if secs < 86400 {
        format!("{}h {}m", secs / 3600, (secs % 3600) / 60)
    } else {
        format!("{}d {}h", secs / 86400, (secs % 86400) / 3600)
    }
}

/// Truncate a string to a maximum length with ellipsis
pub fn truncate(s: &str, max_len: usize) -> String {
    if s.chars().count() <= max_len {
        s.to_string()
    } else {
        let truncated: String = s.chars().take(max_len.saturating_sub(3)).collect();
        format!("{}...", truncated)
    }
}

/// Slugify a string (lowercase, alphanumeric, hyphens)
pub fn slugify(s: &str) -> String {
    use regex::Regex;
    static REGEX: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
        Regex::new(r"[^a-z0-9]+").unwrap()
    });
    let lower = s.to_lowercase();
    let slug = REGEX.replace_all(&lower, "-");
    slug.trim_matches('-').to_string()
}

/// Get MIME type from file extension
pub fn mime_type_from_path(path: &Path) -> String {
    from_path(path).first_or_octet_stream().to_string()
}

/// Get file extension from path
pub fn file_extension(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|s| s.to_lowercase())
}

/// Get file name without extension
pub fn file_stem(path: &Path) -> Option<String> {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .map(|s| s.to_string())
}

/// Sanitize a file name for safe storage
pub fn sanitize_filename(name: &str) -> String {
    use regex::Regex;
    static REGEX: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
        // Use raw string with # delimiter to avoid escaping issues
        Regex::new(r#"[<>:"\/\\|?*\x00-\x1f]"#).unwrap()
    });
    REGEX.replace_all(name, "_").to_string()
}

/// Ensure a directory exists
pub fn ensure_dir(path: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(path)
}

/// Get the size of a file or directory in bytes
pub fn get_size(path: &Path) -> std::io::Result<u64> {
    if path.is_file() {
        Ok(std::fs::metadata(path)?.len())
    } else if path.is_dir() {
        let mut total = 0;
        for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                total += entry.metadata()?.len();
            }
        }
        Ok(total)
    } else {
        Ok(0)
    }
}

/// Format bytes as human-readable string
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB", "PB"];
    let mut size = bytes as f64;
    let mut unit_index = 0;
    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }
    if unit_index == 0 {
        format!("{} {}", bytes, UNITS[unit_index])
    } else {
        format!("{:.2} {}", size, UNITS[unit_index])
    }
}

/// Deep merge two JSON values
pub fn deep_merge_json(base: &mut serde_json::Value, overlay: serde_json::Value) {
    match (base, overlay) {
        (serde_json::Value::Object(base_map), serde_json::Value::Object(overlay_map)) => {
            for (key, value) in overlay_map {
                deep_merge_json(base_map.entry(key).or_insert(serde_json::Value::Null), value);
            }
        }
        (base, overlay) => {
            *base = overlay;
        }
    }
}

/// Flatten a nested JSON object with dot notation keys
pub fn flatten_json(value: &serde_json::Value, prefix: &str, output: &mut HashMap<String, serde_json::Value>) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, val) in map {
                let new_prefix = if prefix.is_empty() {
                    key.clone()
                } else {
                    format!("{}.{}", prefix, key)
                };
                flatten_json(val, &new_prefix, output);
            }
        }
        _ => {
            output.insert(prefix.to_string(), value.clone());
        }
    }
}

/// Parse a query string into a HashMap
pub fn parse_query_string(query: &str) -> HashMap<String, String> {
    url::form_urlencoded::parse(query.as_bytes())
        .into_owned()
        .collect()
}

/// Build a query string from a HashMap
pub fn build_query_string(params: &HashMap<String, String>) -> String {
    url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(params.iter())
        .finish()
}

/// Retry a function with exponential backoff
pub async fn retry_with_backoff<F, Fut, T, E>(
    mut f: F,
    max_retries: u32,
    base_delay: Duration,
    max_delay: Duration,
) -> Result<T, E>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = Result<T, E>>,
    E: std::fmt::Debug,
{
    let mut delay = base_delay;
    for attempt in 0..=max_retries {
        match f().await {
            Ok(result) => return Ok(result),
            Err(e) => {
                if attempt == max_retries {
                    return Err(e);
                }
                tokio::time::sleep(delay).await;
                delay = std::cmp::min(delay * 2, max_delay);
            }
        }
    }
    unreachable!()
}

/// Debounce a function call
pub fn debounce<F>(mut f: F, delay: Duration) -> impl FnMut()
where
    F: FnMut(),
{
    use std::sync::{Arc, Mutex};
    use std::time::Instant;

    let last_call = Arc::new(Mutex::new(None::<Instant>));
    let delay = delay;

    move || {
        let now = Instant::now();
        let mut last = last_call.lock().unwrap();
        if last.map_or(true, |t| now.duration_since(t) >= delay) {
            *last = Some(now);
            f();
        }
    }
}

/// Throttle a function call
pub fn throttle<F>(mut f: F, interval: Duration) -> impl FnMut()
where
    F: FnMut(),
{
    use std::sync::{Arc, Mutex};
    use std::time::Instant;

    let last_call = Arc::new(Mutex::new(None::<Instant>));
    let interval = interval;

    move || {
        let now = Instant::now();
        let mut last = last_call.lock().unwrap();
        if last.map_or(true, |t| now.duration_since(t) >= interval) {
            *last = Some(now);
            f();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_random_string() {
        let s1 = generate_random_string(10);
        let s2 = generate_random_string(10);
        assert_eq!(s1.len(), 10);
        assert_eq!(s2.len(), 10);
        assert_ne!(s1, s2);
    }

    #[test]
    fn test_generate_token() {
        let token = generate_token("koreos", 24);
        assert!(token.starts_with("koreos_"));
        assert_eq!(token.len(), 7 + 1 + 24);
    }

    #[test]
    fn test_sha256_hash() {
        let hash1 = sha256_hash("hello");
        let hash2 = sha256_hash("hello");
        let hash3 = sha256_hash("world");
        assert_eq!(hash1, hash2);
        assert_ne!(hash1, hash3);
        assert_eq!(hash1.len(), 64);
    }

    #[test]
    fn test_base64_encode_decode() {
        let original = b"hello world";
        let encoded = base64_encode(original);
        let decoded = base64_decode(&encoded).unwrap();
        assert_eq!(original.to_vec(), decoded);
    }

    #[test]
    fn test_slugify() {
        assert_eq!(slugify("Hello World"), "hello-world");
        assert_eq!(slugify("My Project 123"), "my-project-123");
        assert_eq!(slugify("  spaces  "), "spaces");
        assert_eq!(slugify("special!@#chars"), "special-chars");
    }

    #[test]
    fn test_truncate() {
        assert_eq!(truncate("hello", 10), "hello");
        assert_eq!(truncate("hello world", 8), "hello...");
        assert_eq!(truncate("hi", 5), "hi");
    }

    #[test]
    fn test_format_duration() {
        assert_eq!(format_duration(Duration::from_secs(30)), "30s");
        assert_eq!(format_duration(Duration::from_secs(90)), "1m 30s");
        assert_eq!(format_duration(Duration::from_secs(3661)), "1h 1m");
        assert_eq!(format_duration(Duration::from_secs(90061)), "1d 1h");
    }

    #[test]
    fn test_format_bytes() {
        assert_eq!(format_bytes(500), "500 B");
        assert_eq!(format_bytes(1024), "1.00 KB");
        assert_eq!(format_bytes(1536), "1.50 KB");
        assert_eq!(format_bytes(1024 * 1024), "1.00 MB");
        assert_eq!(format_bytes(1024 * 1024 * 1024), "1.00 GB");
    }

    #[test]
    fn test_deep_merge_json() {
        let mut base = serde_json::json!({
            "a": 1,
            "b": { "c": 2 }
        });
        let overlay = serde_json::json!({
            "b": { "d": 3 },
            "e": 4
        });
        deep_merge_json(&mut base, overlay);
        assert_eq!(base, serde_json::json!({
            "a": 1,
            "b": { "c": 2, "d": 3 },
            "e": 4
        }));
    }

    #[test]
    fn test_flatten_json() {
        let value = serde_json::json!({
            "a": 1,
            "b": { "c": 2, "d": { "e": 3 } }
        });
        let mut output = HashMap::new();
        flatten_json(&value, "", &mut output);
        assert_eq!(output.get("a"), Some(&serde_json::json!(1)));
        assert_eq!(output.get("b.c"), Some(&serde_json::json!(2)));
        assert_eq!(output.get("b.d.e"), Some(&serde_json::json!(3)));
    }
}