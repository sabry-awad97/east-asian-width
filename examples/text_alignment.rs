//! Example: Text alignment for mixed-width characters
//!
//! This example shows how to align text containing both narrow and wide
//! characters, which is common in internationalized applications.

use east_asian_width::east_asian_width;

/// Text alignment options
#[derive(Debug, Clone, Copy)]
enum Alignment {
    Left,
    Right,
    Center,
}

/// Calculate the display width of a string
fn display_width(text: &str) -> usize {
    text.chars()
        .map(|c| east_asian_width(c as u32).as_usize())
        .sum()
}

/// Align text within a given width
fn align_text(text: &str, width: usize, alignment: Alignment) -> String {
    let text_width = display_width(text);

    if text_width >= width {
        return text.to_string();
    }

    let padding = width - text_width;

    match alignment {
        Alignment::Left => format!("{}{}", text, " ".repeat(padding)),
        Alignment::Right => format!("{}{}", " ".repeat(padding), text),
        Alignment::Center => {
            let left_padding = padding / 2;
            let right_padding = padding - left_padding;
            format!(
                "{}{}{}",
                " ".repeat(left_padding),
                text,
                " ".repeat(right_padding)
            )
        }
    }
}

/// Create a formatted table with proper alignment
fn format_table(
    headers: &[&str],
    rows: &[Vec<&str>],
    widths: &[usize],
    alignments: &[Alignment],
) -> String {
    let mut result = String::new();

    // Header
    result.push('┌');
    for (i, &width) in widths.iter().enumerate() {
        result.push_str(&"─".repeat(width + 2));
        if i < widths.len() - 1 {
            result.push('┬');
        }
    }
    result.push_str("┐\n");

    // Header row
    result.push('│');
    for (&header, (&width, &alignment)) in headers.iter().zip(widths.iter().zip(alignments.iter()))
    {
        result.push(' ');
        result.push_str(&align_text(header, width, alignment));
        result.push_str(" │");
    }
    result.push('\n');

    // Separator
    result.push('├');
    for (i, &width) in widths.iter().enumerate() {
        result.push_str(&"─".repeat(width + 2));
        if i < widths.len() - 1 {
            result.push('┼');
        }
    }
    result.push_str("┤\n");

    // Data rows
    for row in rows {
        result.push('│');
        for (&cell, (&width, &alignment)) in row.iter().zip(widths.iter().zip(alignments.iter())) {
            result.push(' ');
            result.push_str(&align_text(cell, width, alignment));
            result.push_str(" │");
        }
        result.push('\n');
    }

    // Bottom border
    result.push('└');
    for (i, &width) in widths.iter().enumerate() {
        result.push_str(&"─".repeat(width + 2));
        if i < widths.len() - 1 {
            result.push('┴');
        }
    }
    result.push_str("┘\n");

    result
}

/// Create a simple menu with aligned options
fn create_menu(title: &str, options: &[(&str, &str)], width: usize) -> String {
    let mut result = String::new();

    // Title
    result.push_str(&format!("┌{}┐\n", "─".repeat(width + 2)));
    result.push_str(&format!(
        "│ {} │\n",
        align_text(title, width, Alignment::Center)
    ));
    result.push_str(&format!("├{}┤\n", "─".repeat(width + 2)));

    // Options
    for (key, description) in options {
        let option_text = format!("{}: {}", key, description);
        result.push_str(&format!(
            "│ {} │\n",
            align_text(&option_text, width, Alignment::Left)
        ));
    }

    result.push_str(&format!("└{}┘\n", "─".repeat(width + 2)));
    result
}

fn main() {
    println!("Text Alignment Examples");
    println!("======================");
    println!();

    // Basic alignment examples
    let texts = vec![
        "Hello",
        "こんにちは",
        "你好世界",
        "Hello 世界",
        "Café",
        "αβγδε",
    ];

    println!("Basic Alignment (width: 20):");
    println!("Left aligned:");
    for text in &texts {
        println!("  |{}|", align_text(text, 20, Alignment::Left));
    }
    println!();

    println!("Right aligned:");
    for text in &texts {
        println!("  |{}|", align_text(text, 20, Alignment::Right));
    }
    println!();

    println!("Center aligned:");
    for text in &texts {
        println!("  |{}|", align_text(text, 20, Alignment::Center));
    }
    println!();

    // Table example
    println!("Table Example:");
    let headers = vec!["ID", "Name", "Language", "Greeting"];
    let rows = vec![
        vec!["1", "Alice", "English", "Hello"],
        vec!["2", "田中太郎", "日本語", "こんにちは"],
        vec!["3", "李小明", "中文", "你好"],
        vec!["4", "김철수", "한국어", "안녕하세요"],
        vec!["5", "José", "Español", "¡Hola!"],
    ];
    let widths = vec![3, 12, 10, 15];
    let alignments = vec![
        Alignment::Right,  // ID (numbers)
        Alignment::Left,   // Name
        Alignment::Center, // Language
        Alignment::Left,   // Greeting
    ];

    let table = format_table(&headers, &rows, &widths, &alignments);
    println!("{}", table);

    // Menu example
    println!("Menu Example:");
    let menu_options = vec![
        ("1", "新建文件 (New File)"),
        ("2", "打开文件 (Open File)"),
        ("3", "保存文件 (Save File)"),
        ("4", "退出程序 (Exit)"),
    ];
    let menu = create_menu("文件菜单 (File Menu)", &menu_options, 30);
    println!("{}", menu);

    // Progress bar example
    println!("Progress Bar Example:");
    let progress_values = vec![0, 25, 50, 75, 100];
    for progress in progress_values {
        let bar_width = 30;
        let filled = (progress * bar_width) / 100;
        let empty = bar_width - filled;
        let bar = format!("{}{}", "█".repeat(filled), "░".repeat(empty));
        let label = format!("进度 (Progress): {}%", progress);
        println!("  {} [{}]", align_text(&label, 20, Alignment::Left), bar);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_display_width() {
        assert_eq!(display_width("Hello"), 5);
        assert_eq!(display_width("こんにちは"), 10);
        assert_eq!(display_width("Hello世界"), 9);
    }

    #[test]
    fn test_align_left() {
        assert_eq!(align_text("Hi", 5, Alignment::Left), "Hi   ");
        assert_eq!(
            align_text("こんにちは", 12, Alignment::Left),
            "こんにちは  "
        );
    }

    #[test]
    fn test_align_right() {
        assert_eq!(align_text("Hi", 5, Alignment::Right), "   Hi");
        assert_eq!(
            align_text("こんにちは", 12, Alignment::Right),
            "  こんにちは"
        );
    }

    #[test]
    fn test_align_center() {
        assert_eq!(align_text("Hi", 6, Alignment::Center), "  Hi  ");
        assert_eq!(align_text("Hi", 5, Alignment::Center), " Hi  ");
        assert_eq!(
            align_text("こんにちは", 12, Alignment::Center),
            " こんにちは "
        );
    }
}
