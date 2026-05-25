use texttools_trim::trim_lines;

#[test]
fn trim_lines_strips_leading_and_trailing_whitespace_per_line() {
    let input = "  a\n b\n c";
    let output = trim_lines(input);
    assert_eq!(output, "a\nb\nc");
}
