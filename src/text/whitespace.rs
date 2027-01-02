use once_cell::sync::Lazy;
use regex::Regex;

#[expect(
    clippy::expect_used,
    reason = "constant pattern, compiled by the patterns_compile test"
)]
static ALL_WS_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"\s+").expect("the pattern is a valid constant regex"));

pub fn collapse_whitespace(text: &str) -> String {
    ALL_WS_RE.replace_all(text, " ").into_owned()
}

pub fn keep_edge_spaces(raw: &str, inner: &str) -> String {
    let lead = if raw.starts_with(char::is_whitespace) {
        " "
    } else {
        ""
    };
    let trail = if inner.is_empty() || !raw.ends_with(char::is_whitespace) {
        ""
    } else {
        " "
    };
    format!("{lead}{inner}{trail}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns_compile() {
        Lazy::force(&ALL_WS_RE);
    }

    #[test]
    fn test_collapse_whitespace() {
        assert_eq!(collapse_whitespace("hello   world"), "hello world");
        assert_eq!(collapse_whitespace("line1\n\nline2"), "line1 line2");
        assert_eq!(collapse_whitespace("  spaced  out  "), " spaced out ");
    }
}
