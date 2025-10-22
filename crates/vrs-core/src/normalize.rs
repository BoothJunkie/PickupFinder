//! Text normalization for deterministic search
//!
//! Applies Unicode NFC, lowercase, punctuation removal,
//! and number word-to-digit conversion.

use regex::Regex;
use std::sync::OnceLock;
use unicode_normalization::UnicodeNormalization;

/// Normalize text for search
///
/// 1. Unicode NFC normalize
/// 2. Lowercase
/// 3. Replace typographic quotes
/// 4. Remove punctuation except intra-word apostrophes
/// 5. Replace hyphens with spaces
/// 6. Collapse whitespace
/// 7. Convert number words to digits
pub fn normalize_text(text: &str) -> String {
    // Unicode NFD normalization and strip combining marks (diacritics)
    let normalized: String = text
        .nfd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .collect();

    // Lowercase
    let lower = normalized.to_lowercase();

    // Replace typographic quotes with ASCII
    let quotes = lower
        .replace(['\u{2018}', '\u{2019}'], "'")
        .replace(['\u{201C}', '\u{201D}'], "\"");

    // Replace hyphens with spaces (before punctuation removal)
    let no_hyphens = quotes.replace('-', " ");

    // Remove punctuation except apostrophes within words
    let no_punct = remove_punctuation(&no_hyphens);

    // Collapse whitespace
    let collapsed = collapse_whitespace(&no_punct);

    // Convert number words to digits
    let with_numbers = convert_number_words(&collapsed);

    with_numbers
}

/// Remove punctuation except intra-word apostrophes
fn remove_punctuation(text: &str) -> String {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"[^\w\s']|(?:^'|'$)").unwrap()
    });

    re.replace_all(text, " ").to_string()
}

/// Collapse multiple whitespace to single space and trim
fn collapse_whitespace(text: &str) -> String {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"\s+").unwrap());

    re.replace_all(text.trim(), " ").to_string()
}

/// Convert number words to digits (0-9999)
fn convert_number_words(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut result = Vec::new();
    let mut i = 0;

    while i < words.len() {
        if let Some((num, consumed)) = parse_number_sequence(&words[i..]) {
            result.push(num.to_string());
            i += consumed;
        } else {
            result.push(words[i].to_string());
            i += 1;
        }
    }

    result.join(" ")
}

/// Parse a sequence of number words starting at the given slice
/// Returns (number, words_consumed) or None
fn parse_number_sequence(words: &[&str]) -> Option<(i32, usize)> {
    if words.is_empty() {
        return None;
    }

    // Try compound numbers (e.g., "twenty one" -> 21)
    if words.len() >= 2 {
        if let Some(tens) = word_to_tens(words[0]) {
            if let Some(ones) = word_to_digit(words[1]) {
                return Some((tens + ones, 2));
            }
        }

        // Try hundreds (e.g., "one hundred fifteen")
        if words.len() >= 3 && words[1] == "hundred" {
            if let Some(hundreds) = word_to_digit(words[0]) {
                if let Some(rest) = word_to_digit(words[2]) {
                    return Some((hundreds * 100 + rest, 3));
                }
                return Some((hundreds * 100, 2));
            }
        }
    }

    // Try single word
    if let Some(num) = word_to_digit(words[0]) {
        return Some((num, 1));
    }

    if let Some(num) = word_to_tens(words[0]) {
        return Some((num, 1));
    }

    if let Some(num) = ordinal_to_cardinal(words[0]) {
        return Some((num, 1));
    }

    None
}

/// Convert single digit word to number (0-19)
fn word_to_digit(word: &str) -> Option<i32> {
    match word {
        "zero" | "oh" => Some(0),
        "one" => Some(1),
        "two" => Some(2),
        "three" => Some(3),
        "four" => Some(4),
        "five" => Some(5),
        "six" => Some(6),
        "seven" => Some(7),
        "eight" => Some(8),
        "nine" => Some(9),
        "ten" => Some(10),
        "eleven" => Some(11),
        "twelve" => Some(12),
        "thirteen" => Some(13),
        "fourteen" => Some(14),
        "fifteen" => Some(15),
        "sixteen" => Some(16),
        "seventeen" => Some(17),
        "eighteen" => Some(18),
        "nineteen" => Some(19),
        _ => None,
    }
}

/// Convert tens word to number (20-90)
fn word_to_tens(word: &str) -> Option<i32> {
    match word {
        "twenty" => Some(20),
        "thirty" => Some(30),
        "forty" => Some(40),
        "fifty" => Some(50),
        "sixty" => Some(60),
        "seventy" => Some(70),
        "eighty" => Some(80),
        "ninety" => Some(90),
        _ => None,
    }
}

/// Convert ordinal to cardinal
fn ordinal_to_cardinal(word: &str) -> Option<i32> {
    // Remove "th", "st", "nd", "rd" suffix and try to parse
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"^(\d+)(?:st|nd|rd|th)$").unwrap());

    if let Some(caps) = re.captures(word) {
        return caps[1].parse().ok();
    }

    match word {
        "first" => Some(1),
        "second" => Some(2),
        "third" => Some(3),
        "fourth" => Some(4),
        "fifth" => Some(5),
        "sixth" => Some(6),
        "seventh" => Some(7),
        "eighth" => Some(8),
        "ninth" => Some(9),
        "tenth" => Some(10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_to_digit() {
        assert_eq!(word_to_digit("one"), Some(1));
        assert_eq!(word_to_digit("fifteen"), Some(15));
        assert_eq!(word_to_digit("foo"), None);
    }

    #[test]
    fn test_word_to_tens() {
        assert_eq!(word_to_tens("twenty"), Some(20));
        assert_eq!(word_to_tens("ninety"), Some(90));
    }
}
