//! Output formatters for fleet-standard display.

/// Format a comparison table (markdown).
///
/// Short rows and headers are padded with empty cells so that nothing is
/// dropped; `|` is escaped and line breaks become spaces.
pub fn comparison_table(headers: &[&str], rows: &[Vec<String>]) -> String {
    let width = rows.iter().map(Vec::len).fold(headers.len(), usize::max);
    if width == 0 {
        return String::new();
    }
    let line = |cells: Vec<&str>| {
        let mut cells: Vec<String> = cells
            .iter()
            .map(|c| crate::theme::plain(c).replace('|', "\\|"))
            .collect();
        cells.resize(width, String::new());
        format!("| {} |\n", cells.join(" | "))
    };

    let mut out = line(headers.to_vec());
    out.push_str(&format!("|{}|\n", vec!["---"; width].join("|")));
    for row in rows {
        out.push_str(&line(row.iter().map(String::as_str).collect()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_comparison_table() {
        let t = comparison_table(&["A", "B"], &[vec!["1".into(), "2".into()]]);
        assert!(t.contains("| A | B |"));
        assert!(t.contains("|---|---|"));
    }
}
