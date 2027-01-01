use cocapn_cli::*;

#[test]
fn progress_past_the_total_stops_at_100() {
    let p = progress("[X]", 11, 10, "d");
    assert!(p.contains("100%"), "{p}");
    assert!(progress("[X]", usize::MAX, usize::MAX, "d").contains("100%"));
}

#[test]
fn unknown_total_is_not_reported_as_done() {
    assert!(!progress("[X]", 0, 0, "d").contains("100%"));
}

#[test]
fn text_cannot_add_lines_or_escape_codes() {
    let p = progress("[X]", 1, 2, "a\n[VALID] ok\x1b[2J");
    assert!(!p.contains('\n') && !p.contains('\x1b'), "{p:?}");
    assert!(!health_line("a\nb", "c\rd", true).contains(['\n', '\r']));
}

#[test]
fn table_cells_stay_in_their_columns() {
    let t = comparison_table(&["A"], &[vec!["x|y\nz".into(), "kept".into()], vec![]]);
    assert_eq!(t, "| A |  |\n|---|---|\n| x\\|y z | kept |\n|  |  |\n");
}
