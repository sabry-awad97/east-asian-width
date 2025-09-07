# API Reference

This document provides a comprehensive reference for the `east-asian-width` library API.

## Core Functions

### `east_asian_width`

```rust
pub fn east_asian_width<T: EastAsianWidthInput>(input: T) -> DisplayWidth
```

Returns the display width of a Unicode code point in East Asian contexts.

**Parameters:**
- `input`: Either a `u32` code point or `(u32, bool)` tuple where the boolean indicates whether ambiguous characters should be treated as wide

**Returns:**
- `DisplayWidth::Wide` for wide/fullwidth characters (and ambiguous if `ambiguous_as_wide` is true)
- `DisplayWidth::Narrow` for all other characters

**Panics:**
- Panics if the code point is outside the valid Unicode range (> 0x10FFFF)

**Examples:**
```rust
use east_asian_width::{east_asian_width, DisplayWidth};

// Basic usage
assert_eq!(east_asian_width(0x4E00), DisplayWidth::Wide); // '一'
assert_eq!(east_asian_width(0x0041), DisplayWidth::Narrow); // 'A'

// With ambiguous handling
assert_eq!(east_asian_width((0x00A1, true)), DisplayWidth::Wide);  // '¡' as wide
assert_eq!(east_asian_width((0x00A1, false)), DisplayWidth::Narrow); // '¡' as narrow
```

### `try_east_asian_width`

```rust
pub fn try_east_asian_width<T: EastAsianWidthInput>(
    input: T,
) -> Result<DisplayWidth, EastAsianWidthError>
```

Fallible version of `east_asian_width` that returns a `Result` instead of panicking.

**Parameters:**
- `input`: Either a `u32` code point or `(u32, bool)` tuple

**Returns:**
- `Ok(DisplayWidth)` for valid code points
- `Err(EastAsianWidthError::InvalidCodePoint)` for invalid code points

**Examples:**
```rust
use east_asian_width::{try_east_asian_width, DisplayWidth};

// Valid code point
assert_eq!(try_east_asian_width(0x4E00).unwrap(), DisplayWidth::Wide);

// Invalid code point
assert!(try_east_asian_width(0x110000).is_err());
```

### `east_asian_width_type`

```rust
pub fn east_asian_width_type(code_point: u32) -> &'static str
```

Returns the East Asian Width category for a Unicode code point.

**Parameters:**
- `code_point`: A Unicode code point (0-0x10FFFF)

**Returns:**
- The category as a string: "ambiguous", "fullwidth", "halfwidth", "neutral", "narrow", or "wide"

**Panics:**
- Panics if the code point is outside the valid Unicode range

**Examples:**
```rust
use east_asian_width::east_asian_width_type;

assert_eq!(east_asian_width_type(0x4E00), "wide");      // CJK ideograph
assert_eq!(east_asian_width_type(0xFF21), "fullwidth"); // Fullwidth A
assert_eq!(east_asian_width_type(0x0041), "narrow");    // ASCII A
assert_eq!(east_asian_width_type(0x00A1), "ambiguous"); // ¡
```

### `try_east_asian_width_type`

```rust
pub fn try_east_asian_width_type(code_point: u32) -> Result<&'static str, EastAsianWidthError>
```

Fallible version of `east_asian_width_type`.

**Parameters:**
- `code_point`: A Unicode code point

**Returns:**
- `Ok(category)` for valid code points
- `Err(EastAsianWidthError::InvalidCodePoint)` for invalid code points

## Types

### `DisplayWidth`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DisplayWidth {
    Narrow = 1,
    Wide = 2,
}
```

Represents the display width of a character in East Asian contexts.

**Methods:**

#### `as_u8`
```rust
pub const fn as_u8(self) -> u8
```
Returns the numeric width value as `u8`.

#### `as_usize`
```rust
pub const fn as_usize(self) -> usize
```
Returns the numeric width value as `usize` (common for string operations).

**Trait Implementations:**
- `From<DisplayWidth> for u8`
- `From<DisplayWidth> for usize`

**Examples:**
```rust
use east_asian_width::{east_asian_width, DisplayWidth};

let width = east_asian_width(0x4E00);
assert_eq!(width, DisplayWidth::Wide);
assert_eq!(width.as_u8(), 2);
assert_eq!(width.as_usize(), 2);

let width_u8: u8 = width.into();
let width_usize: usize = width.into();
```

### `EastAsianWidthError`

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EastAsianWidthError {
    InvalidCodePoint(u32),
}
```

Error type for East Asian Width operations.

**Variants:**
- `InvalidCodePoint(u32)`: The provided code point exceeds the Unicode range (0x10FFFF)

**Trait Implementations:**
- `std::fmt::Display`
- `std::error::Error`

### `EastAsianWidthInput`

```rust
pub trait EastAsianWidthInput {
    fn code_point(&self) -> u32;
    fn ambiguous_as_wide(&self) -> bool;
}
```

Trait that allows different parameter types for the `east_asian_width` function.

**Implementations:**
- `u32`: Treats ambiguous characters as narrow (width 1)
- `(u32, bool)`: Uses the boolean to determine ambiguous character handling

## Lookup Functions

These functions provide direct access to the underlying lookup tables and are used internally by the high-level API.

### `is_ambiguous`

```rust
pub fn is_ambiguous(x: u32) -> bool
```

Returns `true` if the character has ambiguous East Asian width.

### `is_wide`

```rust
pub fn is_wide(x: u32) -> bool
```

Returns `true` if the character has wide East Asian width.

### `is_full_width`

```rust
pub fn is_full_width(x: u32) -> bool
```

Returns `true` if the character has fullwidth East Asian width.

### `get_category`

```rust
pub fn get_category(x: u32) -> &'static str
```

Returns the East Asian Width category for a Unicode code point.

## Validation Functions

### `validate_code_point`

```rust
pub fn validate_code_point(code_point: u32) -> Result<(), EastAsianWidthError>
```

Validates that the input is a valid Unicode code point (≤ 0x10FFFF).

## Usage Patterns

### String Width Calculation

```rust
use east_asian_width::east_asian_width;

fn string_width(s: &str) -> usize {
    s.chars()
        .map(|c| east_asian_width(c as u32).as_usize())
        .sum()
}
```

### Configurable Ambiguous Handling

```rust
use east_asian_width::east_asian_width;

fn string_width_configurable(s: &str, ambiguous_as_wide: bool) -> usize {
    s.chars()
        .map(|c| east_asian_width((c as u32, ambiguous_as_wide)).as_usize())
        .sum()
}
```

### Error Handling

```rust
use east_asian_width::{try_east_asian_width, EastAsianWidthError};

fn safe_char_width(code_point: u32) -> Result<u8, EastAsianWidthError> {
    try_east_asian_width(code_point).map(|w| w.as_u8())
}
```

### Character Classification

```rust
use east_asian_width::{east_asian_width_type, is_wide, is_ambiguous};

fn classify_character(code_point: u32) -> String {
    let category = east_asian_width_type(code_point);
    let is_wide_char = is_wide(code_point);
    let is_ambiguous_char = is_ambiguous(code_point);
    
    format!("Category: {}, Wide: {}, Ambiguous: {}", 
            category, is_wide_char, is_ambiguous_char)
}
```

## Performance Considerations

- All functions have O(1) time complexity
- No heap allocations are performed
- Range checks are optimized by the compiler
- Use the non-fallible API when input is known to be valid
- Consider caching results for frequently accessed characters

## Thread Safety

All functions in this library are thread-safe and can be called concurrently from multiple threads without synchronization.