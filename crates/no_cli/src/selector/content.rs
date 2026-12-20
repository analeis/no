use super::state::SelectorState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Plain,
    Dim,
    Accent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub style: Style,
}

impl Span {
    #[must_use]
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            style: Style::Plain,
        }
    }

    #[must_use]
    pub fn dim(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            style: Style::Dim,
        }
    }

    #[must_use]
    pub fn accent(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            style: Style::Accent,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub spans: Vec<Span>,
    pub bold: bool,
}

impl Line {
    #[must_use]
    pub const fn new(spans: Vec<Span>) -> Self {
        Self { spans, bold: false }
    }

    #[must_use]
    pub const fn bold_if(mut self, bold: bool) -> Self {
        self.bold = bold;
        self
    }

    #[cfg(test)]
    #[must_use]
    pub fn text(&self) -> String {
        self.spans.iter().map(|span| span.text.as_str()).collect()
    }
}

/// The byte range of `suggestion` that differs from `original`.
#[must_use]
pub fn changed_span(original: &str, suggestion: &str) -> (usize, usize) {
    let prefix: usize = original
        .chars()
        .zip(suggestion.chars())
        .take_while(|(left, right)| left == right)
        .map(|(character, _)| character.len_utf8())
        .sum();
    let suffix: usize = original[prefix..]
        .chars()
        .rev()
        .zip(suggestion[prefix..].chars().rev())
        .take_while(|(left, right)| left == right)
        .map(|(character, _)| character.len_utf8())
        .sum();
    let end = suggestion.len() - suffix;
    (prefix, end.max(prefix))
}

/// Builds the visible lines for the selector.
#[must_use]
pub fn build_lines(state: &SelectorState, script: &str, list_height: usize) -> Vec<Line> {
    let mut lines = vec![Line::new(vec![Span::dim(format!("  {script}"))])];

    if state.is_filtering() || !state.query().is_empty() {
        lines.push(Line::new(vec![Span::accent(format!("/{}", state.query()))]));
    }

    let window = state.window(list_height);
    let total = state.matches().len();

    if window.start > 0 {
        lines.push(Line::new(vec![Span::dim(format!(
            "  ↑ {} more",
            window.start
        ))]));
    }

    for position in window.clone() {
        let Some(index) = state.matches().get(position) else {
            continue;
        };
        let correction = &state.corrections()[*index];
        let selected = position == state.selected();
        let (start, end) = changed_span(script, &correction.script);
        lines.push(
            Line::new(vec![
                Span::accent(if selected { "> " } else { "  " }),
                Span::plain(&correction.script[..start]),
                Span::accent(&correction.script[start..end]),
                Span::plain(&correction.script[end..]),
            ])
            .bold_if(selected),
        );
    }

    if window.end < total {
        lines.push(Line::new(vec![Span::dim(format!(
            "  ↓ {} more",
            total - window.end
        ))]));
    }

    if total == 0 {
        lines.push(Line::new(vec![Span::dim("  no matches")]));
    }

    lines.push(Line::new(vec![Span::dim(
        "[enter] select  [j/k] move  [/] filter  [ctrl+c] abort",
    )]));

    lines
}

#[cfg(test)]
mod tests {
    use super::{Line, Style, build_lines, changed_span};
    use crate::selector::state::SelectorState;
    use no_core::Correction;

    fn corrections() -> Vec<Correction> {
        ["git push", "git pull", "git clone", "ls"]
            .iter()
            .map(|script| Correction::new(*script, 1000, "test"))
            .collect()
    }

    fn accent_text(line: &Line) -> Vec<&str> {
        line.spans
            .iter()
            .filter(|span| span.style == Style::Accent)
            .map(|span| span.text.as_str())
            .collect()
    }

    #[test]
    fn finds_the_changed_range() {
        assert_eq!(changed_span("git psuh", "git push"), (5, 7));
        assert_eq!(changed_span("git", "git push"), (3, 8));
        assert_eq!(changed_span("same", "same"), (4, 4));
        assert_eq!(changed_span("", "new"), (0, 3));
    }

    #[test]
    fn shows_the_failed_command_and_the_selection() {
        let list = corrections();
        let state = SelectorState::new(&list);
        let lines = build_lines(&state, "git psuh", 4);
        assert!(lines[0].text().contains("git psuh"));
        let selected = lines.iter().find(|line| line.bold).unwrap();
        assert!(selected.text().starts_with("> "));
        assert_eq!(accent_text(selected), vec!["> ", "us"]);
        assert!(lines.last().unwrap().text().contains("[enter]"));
    }

    #[test]
    fn pages_a_long_list() {
        let list = corrections();
        let mut state = SelectorState::new(&list);
        state.page_down(2);
        let lines = build_lines(&state, "git psuh", 2);
        let texts: Vec<String> = lines.iter().map(Line::text).collect();
        assert!(texts.iter().any(|text| text.contains("↑ 1 more")));
        assert!(texts.iter().any(|text| text.contains("↓ 1 more")));
    }

    #[test]
    fn shows_the_filter_and_empty_results() {
        let list = corrections();
        let mut state = SelectorState::new(&list);
        state.start_filter();
        state.push_query('l');
        let lines = build_lines(&state, "git psuh", 4);
        assert!(lines.iter().any(|line| line.text() == "/l"));

        state.push_query('x');
        let lines = build_lines(&state, "git psuh", 4);
        assert!(lines.iter().any(|line| line.text().contains("no matches")));
    }
}

#[cfg(test)]
mod property_tests {
    use proptest::prelude::*;

    use super::changed_span;

    proptest! {
        #[test]
        fn changed_span_stays_on_boundaries(original in ".*", suggestion in ".*") {
            let (start, end) = changed_span(&original, &suggestion);
            prop_assert!(start <= end);
            prop_assert!(end <= suggestion.len());
            prop_assert!(suggestion.is_char_boundary(start));
            prop_assert!(suggestion.is_char_boundary(end));
        }
    }
}
