use anyhow::{Context, Result};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// East Asian Width categories mapping
const CATEGORY_NAMES: &[(&str, &str)] = &[
    ("A", "ambiguous"),
    ("F", "fullwidth"),
    ("H", "halfwidth"),
    ("N", "neutral"),
    ("Na", "narrow"),
    ("W", "wide"),
];

const DEFAULT_CATEGORY: &str = "neutral";

/// Independent function names for specific categories
fn get_independent_functions() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    map.insert("ambiguous", "is_ambiguous");
    map.insert("fullwidth", "is_full_width");
    map.insert("wide", "is_wide");
    map
}

/// Convert number to hexadecimal string representation
fn to_hexadecimal(number: u32) -> String {
    if number == 0 {
        "0".to_string()
    } else {
        format!("0x{:X}", number)
    }
}

/// Parse the EastAsianWidth.txt format
fn parse(input: &str) -> Result<HashMap<String, Vec<(u32, u32)>>> {
    // Remove comments and trim
    let cleaned_input = input
        .lines()
        .map(|line| {
            if let Some(comment_pos) = line.find('#') {
                &line[..comment_pos]
            } else {
                line
            }
        })
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n");

    let mut categories: HashMap<String, Vec<(u32, u32)>> = HashMap::new();

    // Initialize categories
    for (_, category) in CATEGORY_NAMES {
        categories.insert(category.to_string(), Vec::new());
    }

    // Parse input and group by category
    for line in cleaned_input.lines() {
        let parts: Vec<&str> = line.split(';').map(|s| s.trim()).collect();
        if parts.len() != 2 {
            continue;
        }

        let range_str = parts[0];
        let east_asian_width_property = parts[1];

        // Find category name
        let category = CATEGORY_NAMES
            .iter()
            .find(|(code, _)| *code == east_asian_width_property)
            .map(|(_, name)| *name)
            .context(format!("Unknown category: {}", east_asian_width_property))?;

        // Parse range
        let range_parts: Vec<&str> = range_str.split("..").collect();
        let start = u32::from_str_radix(range_parts[0], 16)
            .context(format!("Invalid hex number: {}", range_parts[0]))?;
        let end = if range_parts.len() > 1 {
            u32::from_str_radix(range_parts[1], 16)
                .context(format!("Invalid hex number: {}", range_parts[1]))?
        } else {
            start
        };

        categories.get_mut(category).unwrap().push((start, end));
    }

    // Simplify ranges for each category
    for (_, ranges) in categories.iter_mut() {
        ranges.sort_by_key(|&(start, _)| start);
        *ranges = simplify_ranges(ranges.clone());
    }

    Ok(categories)
}

/// Simplify overlapping and adjacent ranges
fn simplify_ranges(mut ranges: Vec<(u32, u32)>) -> Vec<(u32, u32)> {
    if ranges.is_empty() {
        return ranges;
    }

    ranges.sort_by_key(|&(start, _)| start);
    let mut simplified = Vec::new();
    let mut current = ranges[0];

    for &(start, end) in &ranges[1..] {
        if start <= current.1 + 1 {
            // Overlapping or adjacent ranges, merge them
            current.1 = current.1.max(end);
        } else {
            // Non-overlapping range, add current to result and update current
            simplified.push(current);
            current = (start, end);
        }
    }
    simplified.push(current);
    simplified
}

/// Generate Rust functions for the categories
fn generate_functions(categories: &HashMap<String, Vec<(u32, u32)>>) -> HashMap<String, String> {
    let mut functions = HashMap::new();
    let independent_functions = get_independent_functions();
    let mut branches = Vec::new();

    for (category, ranges) in categories {
        if category == DEFAULT_CATEGORY {
            continue;
        }

        let conditions: Vec<String> = ranges
            .iter()
            .map(|&(start, end)| {
                if start == end {
                    format!("x == {}", to_hexadecimal(start))
                } else {
                    format!(
                        "({}..={}).contains(&x)",
                        to_hexadecimal(start),
                        to_hexadecimal(end)
                    )
                }
            })
            .collect();

        if let Some(&function_name) = independent_functions.get(category.as_str()) {
            let function_code = format!(
                "pub fn {}(x: u32) -> bool {{\n    {}\n}}",
                function_name,
                conditions.join("\n        || ")
            );
            functions.insert(function_name.to_string(), function_code);
            branches.push(format!(
                "    if {}(x) {{ return \"{}\"; }}",
                function_name, category
            ));
        } else {
            branches.push(format!(
                "    if {} {{\n        return \"{}\";\n    }}",
                conditions.join("\n        || "),
                category
            ));
        }
    }

    let get_category_function = format!(
        "pub fn get_category(x: u32) -> &'static str {{\n{}\n\n    \"{}\"\n}}",
        branches.join("\n\n"),
        DEFAULT_CATEGORY
    );

    functions.insert("get_category".to_string(), get_category_function);
    functions
}

fn main() -> Result<()> {
    println!("Fetching Unicode EastAsianWidth data...");

    // Fetch the Unicode data
    let response =
        reqwest::blocking::get("https://www.unicode.org/Public/UCD/latest/ucd/EastAsianWidth.txt")
            .context("Failed to fetch EastAsianWidth.txt")?;

    let text = response.text().context("Failed to read response text")?;

    println!("Parsing Unicode data...");
    let parsed = parse(&text)?;

    println!("Generating lookup functions...");
    let functions = generate_functions(&parsed);

    // Generate the Rust code
    let mut code_parts = Vec::new();
    code_parts.push("// Generated code.".to_string());
    code_parts.push("".to_string());

    // Add all functions
    for code in functions.values() {
        code_parts.push(code.clone());
        code_parts.push("".to_string());
    }

    let final_code = code_parts.join("\n");

    // Write the generated lookup code
    let lookup_path = Path::new("src").join("lookup.rs");
    fs::write(&lookup_path, final_code).context("Failed to write lookup.rs")?;

    // Write the raw EastAsianWidth.txt data
    let data_path = Path::new("data").join("EastAsianWidth.txt");
    fs::write(&data_path, &text).context("Failed to write EastAsianWidth.txt")?;

    println!("Build completed successfully!");
    println!("Generated files:");
    println!("  - {}", lookup_path.display());
    println!("  - {}", data_path.display());

    Ok(())
}
