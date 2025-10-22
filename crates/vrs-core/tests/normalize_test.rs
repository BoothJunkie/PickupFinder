use vrs_core::normalize::normalize_text;

#[test]
fn test_basic_normalization() {
    assert_eq!(normalize_text("Hello World"), "hello world");
    assert_eq!(normalize_text("  extra   spaces  "), "extra spaces");
}

#[test]
fn test_punctuation_removal() {
    assert_eq!(normalize_text("Hello, World!"), "hello world");
    assert_eq!(normalize_text("test...dots"), "test dots");
    assert_eq!(normalize_text("it's"), "it's"); // Keep apostrophe
}

#[test]
fn test_hyphen_to_space() {
    assert_eq!(normalize_text("twenty-one"), "21"); // Hyphen to space enables number conversion
    assert_eq!(normalize_text("state-of-the-art"), "state of the art");
}

#[test]
fn test_number_normalization() {
    assert_eq!(normalize_text("one two three"), "1 2 3");
    assert_eq!(normalize_text("twenty-one"), "21");
    assert_eq!(normalize_text("one hundred fifteen"), "115");
    assert_eq!(normalize_text("slide 115"), "slide 115");
    assert_eq!(normalize_text("slide one fifteen"), "slide 1 15");
}

#[test]
fn test_ordinals() {
    assert_eq!(normalize_text("first"), "1");
    assert_eq!(normalize_text("second"), "2");
    assert_eq!(normalize_text("115th"), "115");
}

#[test]
fn test_unicode_normalization() {
    assert_eq!(normalize_text("café"), "cafe");
    assert_eq!(normalize_text("naïve"), "naive");
}
