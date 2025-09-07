use crate::{DisplayWidth, east_asian_width, east_asian_width_type};

#[test]
fn test_wide_character() {
    // Test '字' character (U+5B57)
    let fixture = 0x5B57; // '字'.codePointAt() equivalent
    assert_eq!(east_asian_width(fixture), DisplayWidth::Wide);
    assert_eq!(east_asian_width_type(fixture), "wide");
}

#[test]
fn test_ambiguous_character() {
    // Test '⛣' character (U+26E3)
    let fixture = 0x26E3; // '⛣'.codePointAt() equivalent

    // With ambiguous_as_wide: true
    assert_eq!(east_asian_width((fixture, true)), DisplayWidth::Wide);

    // Default behavior (ambiguous_as_wide: false)
    assert_eq!(east_asian_width(fixture), DisplayWidth::Narrow);
    assert_eq!(east_asian_width_type(fixture), "ambiguous");
}

#[test]
#[should_panic(expected = "Invalid Unicode code point")]
fn test_validate_east_asian_width() {
    // Test invalid code point (beyond Unicode range)
    east_asian_width(0x110000);
}

#[test]
#[should_panic(expected = "Invalid Unicode code point")]
fn test_validate_east_asian_width_type() {
    // Test invalid code point (beyond Unicode range)
    east_asian_width_type(0x110000);
}

#[test]
fn test_fullwidth_characters() {
    // Test fullwidth characters
    let fullwidth_chars = [0xFF01, 0xFF21, 0xFF41, 0xFF10]; // ！Ａａ０
    for &code_point in &fullwidth_chars {
        assert_eq!(east_asian_width(code_point), DisplayWidth::Wide);
        assert_eq!(east_asian_width_type(code_point), "fullwidth");
    }
}

#[test]
fn test_narrow_characters() {
    // Test basic ASCII characters
    let narrow_chars = [0x0041, 0x0061, 0x0030]; // A, a, 0
    for &code_point in &narrow_chars {
        assert_eq!(east_asian_width(code_point), DisplayWidth::Narrow);
        // Note: These might be "narrow" or "neutral" depending on Unicode data
        let category = east_asian_width_type(code_point);
        assert!(category == "narrow" || category == "neutral");
    }
}

#[test]
fn test_cjk_characters() {
    // Test CJK Unified Ideographs
    let cjk_chars = [0x4E00, 0x4E01]; // 一乁
    for &code_point in &cjk_chars {
        assert_eq!(east_asian_width(code_point), DisplayWidth::Wide);
        assert_eq!(east_asian_width_type(code_point), "wide");
    }
}

#[test]
fn test_hiragana_katakana() {
    // Test Hiragana and Katakana
    let japanese_chars = [0x3042, 0x30A2]; // あア
    for &code_point in &japanese_chars {
        assert_eq!(east_asian_width(code_point), DisplayWidth::Wide);
        assert_eq!(east_asian_width_type(code_point), "wide");
    }
}

#[test]
fn test_hangul() {
    // Test Hangul Syllables
    let hangul_char = 0xAC00; // 가
    assert_eq!(east_asian_width(hangul_char), DisplayWidth::Wide);
    assert_eq!(east_asian_width_type(hangul_char), "wide");
}

#[test]
fn test_boundary_values() {
    // Test boundary Unicode code points
    assert_eq!(east_asian_width(0x0000), DisplayWidth::Narrow); // NULL
    assert_eq!(east_asian_width(0x10FFFF), DisplayWidth::Narrow); // Last valid Unicode code point
}
