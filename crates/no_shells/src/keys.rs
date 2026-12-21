//! Parsing and rendering of recovery key bindings.

/// A parsed key sequence, kept in canonical form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeySequence {
    tokens: Vec<String>,
}

impl Default for KeySequence {
    fn default() -> Self {
        Self::parse("C-x C-r").expect("the default key sequence is valid")
    }
}

impl KeySequence {
    /// Parses a sequence like `C-x C-r`, `M-r` or `C-x x`. Each token is a
    /// single character, `C-<char>` or `M-<char>`, up to four tokens.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        let tokens: Vec<String> = value.split_whitespace().map(String::from).collect();
        if tokens.is_empty() || tokens.len() > 4 || !tokens.iter().all(|token| valid(token)) {
            return None;
        }
        Some(Self { tokens })
    }

    /// The canonical form shown to the user.
    #[must_use]
    pub fn display(&self) -> String {
        self.tokens.join(" ")
    }

    /// The sequence for a bash `bind` key.
    #[must_use]
    pub fn bash(&self) -> String {
        self.tokens
            .iter()
            .map(|token| match token.split_once('-') {
                Some(("C", character)) => format!("\\C-{character}"),
                Some(("M", character)) => format!("\\e{character}"),
                _ => token.clone(),
            })
            .collect()
    }

    /// The sequence for a fish `bind` key.
    #[must_use]
    pub fn fish(&self) -> String {
        self.tokens
            .iter()
            .map(|token| match token.split_once('-') {
                Some(("C", character)) => format!("\\c{character}"),
                Some(("M", character)) => format!("\\e{character}"),
                _ => token.clone(),
            })
            .collect()
    }

    /// The sequence for a zsh `bindkey` key.
    #[must_use]
    pub fn zsh(&self) -> String {
        self.tokens
            .iter()
            .map(|token| match token.split_once('-') {
                Some(("C", character)) => {
                    format!("^{}", character.to_uppercase())
                }
                Some(("M", character)) => format!("^[{character}"),
                _ => token.clone(),
            })
            .collect()
    }
}

fn valid(token: &str) -> bool {
    match token.split_once('-') {
        Some(("C" | "M", rest)) => rest.chars().count() == 1,
        _ => token.chars().count() == 1,
    }
}

#[cfg(test)]
mod tests {
    use super::KeySequence;

    #[test]
    fn parses_and_displays() {
        assert_eq!(KeySequence::parse("C-x C-r").unwrap().display(), "C-x C-r");
        assert_eq!(KeySequence::parse("  M-r ").unwrap().display(), "M-r");
        assert_eq!(KeySequence::parse("C-x x").unwrap().display(), "C-x x");
    }

    #[test]
    fn rejects_invalid_sequences() {
        for value in ["", "C-", "C-xy", "X-a", "C-x C-r C-t C-y C-u"] {
            assert!(KeySequence::parse(value).is_none(), "{value}");
        }
    }

    #[test]
    fn renders_for_each_shell() {
        let key = KeySequence::parse("C-x C-r").unwrap();
        assert_eq!(key.bash(), r"\C-x\C-r");
        assert_eq!(key.fish(), r"\cx\cr");
        assert_eq!(key.zsh(), "^X^R");

        let meta = KeySequence::parse("M-r").unwrap();
        assert_eq!(meta.bash(), r"\er");
        assert_eq!(meta.fish(), r"\er");
        assert_eq!(meta.zsh(), "^[r");

        let plain = KeySequence::parse("x").unwrap();
        assert_eq!(plain.bash(), "x");
        assert_eq!(plain.fish(), "x");
        assert_eq!(plain.zsh(), "x");
    }

    #[test]
    fn has_a_default() {
        assert_eq!(KeySequence::default().display(), "C-x C-r");
    }
}
