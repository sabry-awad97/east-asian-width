//! Example: Calculate terminal display width of strings
//!
//! This example demonstrates how to calculate the display width of strings
//! for terminal applications, handling mixed ASCII and CJK text.

use east_asian_width::east_asian_width;

/// Calculate the display width of a string for terminal rendering
fn terminal_width(text: &str) -> usize {
    text.chars()
        .map(|c| east_asian_width(c as u32).as_usize())
        .sum()
}

/// Calculate width with configurable ambiguous character handling
fn terminal_width_with_config(text: &str, ambiguous_as_wide: bool) -> usize {
    text.chars()
        .map(|c| east_asian_width((c as u32, ambiguous_as_wide)).as_usize())
        .sum()
}

/// Pad a string to a specific width for terminal alignment
fn pad_to_width(text: &str, target_width: usize) -> String {
    let current_width = terminal_width(text);
    if current_width >= target_width {
        text.to_string()
    } else {
        let padding = " ".repeat(target_width - current_width);
        format!("{}{}", text, padding)
    }
}

/// Truncate a string to fit within a specific width
fn truncate_to_width(text: &str, max_width: usize) -> String {
    let mut result = String::new();
    let mut current_width = 0;

    for ch in text.chars() {
        let char_width = east_asian_width(ch as u32).as_usize();
        if current_width + char_width > max_width {
            break;
        }
        result.push(ch);
        current_width += char_width;
    }

    result
}

fn main() {
    // Example strings with different character types
    let examples = vec![
        "Hello World",       // ASCII only
        "こんにちは",        // Japanese Hiragana
        "你好世界",          // Chinese
        "Hello 世界",        // Mixed ASCII and CJK
        "Café naïve résumé", // ASCII with accents
        "αβγδε",             // Greek (ambiguous)
        "Ａｂｃ１２３",      // Fullwidth ASCII
    ];

    println!("Terminal Width Examples");
    println!("====================");
    println!();

    // Basic width calculation
    println!("Basic Width Calculation:");
    for text in &examples {
        let width = terminal_width(text);
        println!("  {:20} → {} columns", format!("\"{}\"", text), width);
    }
    println!();

    // Ambiguous character handling
    println!("Ambiguous Character Handling:");
    let ambiguous_text = "αβγ→←";
    println!("  Text: \"{}\"", ambiguous_text);
    println!(
        "  Narrow: {} columns",
        terminal_width_with_config(ambiguous_text, false)
    );
    println!(
        "  Wide:   {} columns",
        terminal_width_with_config(ambiguous_text, true)
    );
    println!();

    // Padding example
    println!("Padding to Fixed Width (20 columns):");
    for text in &examples {
        let padded = pad_to_width(text, 20);
        println!("  |{}|", padded);
    }
    println!();

    // Truncation example
    println!("Truncation to Fixed Width (10 columns):");
    for text in &examples {
        let truncated = truncate_to_width(text, 10);
        let width = terminal_width(&truncated);
        println!(
            "  {:20} → \"{}\" ({} columns)",
            format!("\"{}\"", text),
            truncated,
            width
        );
    }
    println!();

    // Table formatting example
    println!("Table Formatting Example:");
    let data = vec![
        ("Name", "Language", "Greeting"),
        ("Alice", "English", "Hello"),
        ("田中", "日本語", "こんにちは"),
        ("李明", "中文", "你好"),
        ("김철수", "한국어", "안녕하세요"),
    ];

    // Calculate column widths
    let col_widths = [12, 10, 15];

    for (i, row) in data.iter().enumerate() {
        if i == 1 {
            // Print separator
            println!("  {}", "-".repeat(col_widths.iter().sum::<usize>() + 6));
        }

        let formatted_row = format!(
            "  {} | {} | {}",
            pad_to_width(row.0, col_widths[0]),
            pad_to_width(row.1, col_widths[1]),
            pad_to_width(row.2, col_widths[2])
        );
        println!("{}", formatted_row);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_terminal_width() {
        assert_eq!(terminal_width("Hello"), 5);
        assert_eq!(terminal_width("こんにちは"), 10); // 5 chars × 2 width
        assert_eq!(terminal_width("Hello世界"), 9); // 5×1 + 2×2
    }

    #[test]
    fn test_padding() {
        assert_eq!(pad_to_width("Hi", 5), "Hi   ");
        assert_eq!(pad_to_width("こんにちは", 10), "こんにちは");
        assert_eq!(pad_to_width("Hi", 2), "Hi");
    }

    #[test]
    fn test_truncation() {
        assert_eq!(truncate_to_width("Hello World", 5), "Hello");
        assert_eq!(truncate_to_width("こんにちは", 6), "こんに");
        assert_eq!(truncate_to_width("Hello世界", 7), "Hello世");
    }
}
