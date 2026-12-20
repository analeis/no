use std::ops::Range;

use no_core::Correction;

/// The selection state of the interactive list, independent of the terminal.
pub struct SelectorState<'a> {
    corrections: &'a [Correction],
    matches: Vec<usize>,
    selected: usize,
    query: String,
    filtering: bool,
}

impl<'a> SelectorState<'a> {
    #[must_use]
    pub fn new(corrections: &'a [Correction]) -> Self {
        Self {
            corrections,
            matches: (0..corrections.len()).collect(),
            selected: 0,
            query: String::new(),
            filtering: false,
        }
    }

    pub const fn next(&mut self) {
        if !self.matches.is_empty() {
            self.selected = (self.selected + 1) % self.matches.len();
        }
    }

    pub fn previous(&mut self) {
        if !self.matches.is_empty() {
            self.selected = self
                .selected
                .checked_sub(1)
                .unwrap_or(self.matches.len() - 1);
        }
    }

    pub fn page_down(&mut self, page: usize) {
        if !self.matches.is_empty() {
            self.selected = (self.selected + page).min(self.matches.len() - 1);
        }
    }

    pub const fn page_up(&mut self, page: usize) {
        self.selected = self.selected.saturating_sub(page);
    }

    pub const fn start_filter(&mut self) {
        self.filtering = true;
    }

    pub const fn stop_filter(&mut self) {
        self.filtering = false;
    }

    pub fn clear_filter(&mut self) {
        self.query.clear();
        self.filtering = false;
        self.apply_filter();
    }

    pub fn push_query(&mut self, character: char) {
        self.query.push(character);
        self.apply_filter();
    }

    pub fn pop_query(&mut self) {
        self.query.pop();
        self.apply_filter();
    }

    fn apply_filter(&mut self) {
        let query = self.query.to_lowercase();
        self.matches = self
            .corrections
            .iter()
            .enumerate()
            .filter(|(_, correction)| {
                query.is_empty() || correction.script.to_lowercase().contains(&query)
            })
            .map(|(index, _)| index)
            .collect();
        self.selected = 0;
    }

    #[must_use]
    pub fn selected_index(&self) -> Option<usize> {
        self.matches.get(self.selected).copied()
    }

    #[must_use]
    pub const fn corrections(&self) -> &'a [Correction] {
        self.corrections
    }

    #[must_use]
    pub fn matches(&self) -> &[usize] {
        &self.matches
    }

    #[must_use]
    pub const fn selected(&self) -> usize {
        self.selected
    }

    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    #[must_use]
    pub const fn is_filtering(&self) -> bool {
        self.filtering
    }

    /// The positions of `matches` that fit in a list of `height` lines,
    /// centered on the selection.
    #[must_use]
    pub fn window(&self, height: usize) -> Range<usize> {
        let total = self.matches.len();
        if total == 0 {
            return 0..0;
        }
        let height = height.max(1).min(total);
        let start = self.selected.saturating_sub(height / 2).min(total - height);
        start..start + height
    }
}

#[cfg(test)]
mod tests {
    use super::SelectorState;
    use no_core::Correction;

    fn corrections() -> Vec<Correction> {
        ["git push", "git pull", "git clone", "ls"]
            .iter()
            .map(|script| Correction::new(*script, 1000, "test"))
            .collect()
    }

    #[test]
    fn navigation_wraps() {
        let list = corrections();
        let mut state = SelectorState::new(&list);
        state.previous();
        assert_eq!(state.selected(), 3);
        state.next();
        assert_eq!(state.selected(), 0);
        state.page_down(2);
        assert_eq!(state.selected(), 2);
        state.page_down(10);
        assert_eq!(state.selected(), 3);
        state.page_up(10);
        assert_eq!(state.selected(), 0);
    }

    #[test]
    fn navigation_is_safe_without_matches() {
        let list = corrections();
        let mut state = SelectorState::new(&list);
        state.push_query('x');
        assert_eq!(state.matches(), &[] as &[usize]);
        state.next();
        state.previous();
        assert_eq!(state.selected_index(), None);
    }

    #[test]
    fn filtering_narrows_and_restores() {
        let list = corrections();
        let mut state = SelectorState::new(&list);
        state.start_filter();
        state.push_query('g');
        state.push_query('i');
        state.push_query('t');
        assert_eq!(state.matches(), &[0, 1, 2]);
        state.push_query(' ');
        state.push_query('p');
        state.push_query('u');
        assert_eq!(state.matches(), &[0, 1]);
        assert_eq!(state.selected_index(), Some(0));

        state.pop_query();
        state.pop_query();
        state.pop_query();
        state.pop_query();
        assert_eq!(state.matches(), &[0, 1, 2]);

        state.clear_filter();
        assert_eq!(state.matches(), &[0, 1, 2, 3]);
        assert!(!state.is_filtering());
        assert_eq!(state.query(), "");
    }

    #[test]
    fn filtering_is_case_insensitive() {
        let list = corrections();
        let mut state = SelectorState::new(&list);
        state.push_query('L');
        state.push_query('S');
        assert_eq!(state.matches(), &[3]);
    }

    #[test]
    fn window_follows_the_selection() {
        let list = corrections();
        let mut state = SelectorState::new(&list);
        assert_eq!(state.window(2), 0..2);
        state.page_down(2);
        assert_eq!(state.window(2), 1..3);
        state.page_down(1);
        assert_eq!(state.window(2), 2..4);
        assert_eq!(state.window(10), 0..4);

        let empty: Vec<Correction> = Vec::new();
        assert_eq!(SelectorState::new(&empty).window(2), 0..0);
    }
}

#[cfg(test)]
mod property_tests {
    use no_core::Correction;
    use proptest::prelude::*;

    use super::SelectorState;

    proptest! {
        #[test]
        fn window_contains_the_selection(total in 0usize..40, height in 1usize..8, page in 0usize..50) {
            let corrections: Vec<Correction> = (0..total)
                .map(|index| Correction::new(format!("cmd {index}"), 1000, "test"))
                .collect();
            let mut state = SelectorState::new(&corrections);
            state.page_down(page);
            if total > 0 {
                let window = state.window(height);
                prop_assert!(window.start <= state.selected());
                prop_assert!(state.selected() < window.end);
                prop_assert!(window.end <= total);
                prop_assert!(window.len() <= height);
            }
        }
    }
}
