//! Query processing and normalization

use crate::normalize::normalize_text;

/// Normalize a search query using the same rules as transcript normalization
pub fn normalize_query(query: &str) -> String {
    normalize_text(query)
}

/// Split a long query into overlapping windows
///
/// For queries >= 5 words, split into 4-word overlapping windows.
/// For shorter queries, return the whole query.
pub fn window_query(query: &str) -> Vec<String> {
    let words: Vec<&str> = query.split_whitespace().collect();

    if words.len() < 5 {
        return vec![query.to_string()];
    }

    let mut windows = Vec::new();
    for i in 0..=words.len() - 4 {
        let window = words[i..i + 4].join(" ");
        windows.push(window);
    }

    windows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_query() {
        assert_eq!(normalize_query("Hello, World!"), "hello world");
        assert_eq!(normalize_query("slide 115"), "slide 115");
    }

    #[test]
    fn test_window_query_short() {
        let windows = window_query("short query");
        assert_eq!(windows, vec!["short query"]);
    }

    #[test]
    fn test_window_query_long() {
        let windows = window_query("this is a very long query with many words");
        assert_eq!(windows.len(), 6); // 9 words, so 6 windows of 4 words
        assert_eq!(windows[0], "this is a very");
        assert_eq!(windows[1], "is a very long");
        assert_eq!(windows[5], "query with many words");
    }
}
