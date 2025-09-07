/// Error type for East Asian Width operations
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EastAsianWidthError {
    /// Invalid Unicode code point (exceeds 0x10FFFF)
    InvalidCodePoint(u32),
}

impl std::fmt::Display for EastAsianWidthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EastAsianWidthError::InvalidCodePoint(cp) => {
                write!(f, "Code point 0x{:X} exceeds Unicode range (0x10FFFF)", cp)
            }
        }
    }
}

impl std::error::Error for EastAsianWidthError {}

/// Validates that the input is a valid Unicode code point
pub fn validate_code_point(code_point: u32) -> Result<(), EastAsianWidthError> {
    if code_point > 0x10FFFF {
        return Err(EastAsianWidthError::InvalidCodePoint(code_point));
    }
    Ok(())
}
