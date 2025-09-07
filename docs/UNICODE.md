# Unicode East Asian Width Reference

This document provides detailed information about Unicode East Asian Width properties and how they are implemented in this library.

## Overview

The East Asian Width property is defined in Unicode Standard Annex #11 (UAX #11) and determines how characters should be displayed in East Asian typography contexts, particularly for terminal applications and monospace fonts.

## East Asian Width Categories

### Narrow (Na)

Characters that are always narrow in East Asian contexts.

**Display Width**: 1 column  
**Examples**: Basic Latin letters (A-Z, a-z), digits (0-9)  
**Unicode Ranges**: U+0020-U+007E (Basic Latin printable characters)

```rust
assert_eq!(east_asian_width_type(0x0041), "narrow"); // 'A'
assert_eq!(east_asian_width(0x0041), DisplayWidth::Narrow);
```

### Wide (W)

Characters that are always wide in East Asian contexts.

**Display Width**: 2 columns  
**Examples**: CJK ideographs, Hiragana, Katakana, Hangul syllables  
**Unicode Ranges**: 
- U+4E00-U+9FFF (CJK Unified Ideographs)
- U+3040-U+309F (Hiragana)
- U+30A0-U+30FF (Katakana)
- U+AC00-U+D7AF (Hangul Syllables)

```rust
assert_eq!(east_asian_width_type(0x4E00), "wide"); // '一'
assert_eq!(east_asian_width(0x4E00), DisplayWidth::Wide);
```

### Fullwidth (F)

Characters that are wide when used in East Asian contexts.

**Display Width**: 2 columns  
**Examples**: Fullwidth ASCII variants, ideographic space  
**Unicode Ranges**:
- U+FF01-U+FF60 (Fullwidth ASCII variants)
- U+FFE0-U+FFE6 (Fullwidth symbols)
- U+3000 (Ideographic space)

```rust
assert_eq!(east_asian_width_type(0xFF21), "fullwidth"); // 'Ａ'
assert_eq!(east_asian_width(0xFF21), DisplayWidth::Wide);
```

### Halfwidth (H)

Characters that are narrow when used in East Asian contexts.

**Display Width**: 1 column  
**Examples**: Halfwidth Katakana, halfwidth Hangul  
**Unicode Ranges**:
- U+FF61-U+FFBE (Halfwidth Katakana)
- U+FFC2-U+FFDC (Halfwidth Hangul)

```rust
assert_eq!(east_asian_width_type(0xFF61), "halfwidth"); // '｡'
assert_eq!(east_asian_width(0xFF61), DisplayWidth::Narrow);
```

### Ambiguous (A)

Characters that can be either narrow or wide depending on context.

**Display Width**: 1 or 2 columns (configurable)  
**Examples**: Greek letters, Cyrillic letters, mathematical symbols  
**Unicode Ranges**:
- U+00A1, U+00A4, U+00A7-U+00A8 (Latin-1 Supplement)
- U+0391-U+03A9 (Greek uppercase)
- U+03B1-U+03C9 (Greek lowercase)
- U+0410-U+044F (Cyrillic)

```rust
assert_eq!(east_asian_width_type(0x00A1), "ambiguous"); // '¡'
assert_eq!(east_asian_width(0x00A1), DisplayWidth::Narrow); // Default
assert_eq!(east_asian_width((0x00A1, true)), DisplayWidth::Wide); // Explicit wide
```

### Neutral (N)

Characters that do not occur in East Asian contexts.

**Display Width**: 1 column  
**Examples**: Most symbols, punctuation, control characters  
**Default Category**: Characters not explicitly assigned to other categories

```rust
assert_eq!(east_asian_width_type(0x0020), "neutral"); // Space
assert_eq!(east_asian_width(0x0020), DisplayWidth::Narrow);
```

## Implementation Details

### Lookup Table Generation

The library generates optimized lookup tables from the official Unicode data:

1. **Data Source**: `https://www.unicode.org/Public/UCD/latest/ucd/EastAsianWidth.txt`
2. **Processing**: Ranges are parsed and optimized for fast lookups
3. **Code Generation**: Rust functions are generated with range checks

### Range Optimization

Unicode ranges are optimized for performance:

```rust
// Original ranges might be: 4E00, 4E01, 4E02-4E03, 4E04
// Optimized to: 4E00-4E04 (single range check)
(0x4E00..=0x4E04).contains(&x)
```

### Function Organization

The lookup functions are organized by frequency:

1. **Most Common**: `neutral` (default case)
2. **Common**: `narrow`, `wide`
3. **Less Common**: `fullwidth`, `halfwidth`
4. **Rare**: `ambiguous`

## Unicode Version Compatibility

This library is based on Unicode 15.0.0 data. The East Asian Width property is generally stable across Unicode versions, with new assignments primarily affecting:

- New emoji and symbols
- New CJK ideographs
- New scripts and writing systems

### Updating Unicode Data

To update to a newer Unicode version:

```bash
make generate
```

This will fetch the latest Unicode data and regenerate the lookup tables.

## Character Examples by Category

### CJK Characters (Wide)

```rust
// Chinese
assert_eq!(east_asian_width(0x4E2D), DisplayWidth::Wide); // 中
assert_eq!(east_asian_width(0x6587), DisplayWidth::Wide); // 文

// Japanese Hiragana
assert_eq!(east_asian_width(0x3042), DisplayWidth::Wide); // あ
assert_eq!(east_asian_width(0x3044), DisplayWidth::Wide); // い

// Japanese Katakana
assert_eq!(east_asian_width(0x30A2), DisplayWidth::Wide); // ア
assert_eq!(east_asian_width(0x30A4), DisplayWidth::Wide); // イ

// Korean Hangul
assert_eq!(east_asian_width(0xAC00), DisplayWidth::Wide); // 가
assert_eq!(east_asian_width(0xB098), DisplayWidth::Wide); // 나
```

### Fullwidth Characters (Wide)

```rust
// Fullwidth ASCII
assert_eq!(east_asian_width(0xFF21), DisplayWidth::Wide); // Ａ
assert_eq!(east_asian_width(0xFF41), DisplayWidth::Wide); // ａ
assert_eq!(east_asian_width(0xFF10), DisplayWidth::Wide); // ０

// Fullwidth punctuation
assert_eq!(east_asian_width(0xFF01), DisplayWidth::Wide); // ！
assert_eq!(east_asian_width(0xFF1F), DisplayWidth::Wide); // ？
```

### Ambiguous Characters

```rust
// Greek letters
assert_eq!(east_asian_width_type(0x03B1), "ambiguous"); // α
assert_eq!(east_asian_width_type(0x03B2), "ambiguous"); // β

// Mathematical symbols
assert_eq!(east_asian_width_type(0x2190), "ambiguous"); // ←
assert_eq!(east_asian_width_type(0x2192), "ambiguous"); // →

// Box drawing (some)
assert_eq!(east_asian_width_type(0x2500), "ambiguous"); // ─
```

## Best Practices

### Terminal Applications

For terminal applications, consider the user's locale and font:

```rust
fn should_treat_ambiguous_as_wide() -> bool {
    // Check locale, terminal type, or user preference
    std::env::var("LC_CTYPE")
        .map(|locale| locale.contains("CJK") || locale.contains("East_Asian"))
        .unwrap_or(false)
}

fn get_display_width(ch: u32) -> u8 {
    let ambiguous_as_wide = should_treat_ambiguous_as_wide();
    east_asian_width((ch, ambiguous_as_wide)).as_u8()
}
```

### Text Editors

For text editors, provide user configuration:

```rust
struct EditorConfig {
    ambiguous_as_wide: bool,
}

impl EditorConfig {
    fn char_width(&self, ch: u32) -> u8 {
        east_asian_width((ch, self.ambiguous_as_wide)).as_u8()
    }
}
```

## References

- [Unicode Standard Annex #11: East Asian Width](https://www.unicode.org/reports/tr11/)
- [Unicode Character Database](https://www.unicode.org/ucd/)
- [East Asian Width Data File](https://www.unicode.org/Public/UCD/latest/ucd/EastAsianWidth.txt)