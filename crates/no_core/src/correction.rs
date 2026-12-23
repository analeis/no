/// One suggested replacement for a failed command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Correction {
    /// The corrected command.
    pub script: String,
    /// Lower values are shown first.
    pub priority: i32,
    /// The rule that produced the correction.
    pub rule: String,
}

impl Correction {
    /// Creates a correction for `rule` with the given priority.
    pub fn new(script: impl Into<String>, priority: i32, rule: &str) -> Self {
        Self {
            script: script.into(),
            priority,
            rule: rule.to_string(),
        }
    }
}

/// How strongly the best correction stands out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confidence {
    /// A single strong correction.
    High,
    /// Several plausible corrections.
    Medium,
    /// No correction.
    Low,
}

impl Confidence {
    /// Rates a ranked list. The best correction is decisive when it is alone
    /// or when its priority is at most half of the runner up.
    #[must_use]
    pub fn assess(corrections: &[Correction]) -> Self {
        match corrections {
            [] => Self::Low,
            [_] => Self::High,
            [first, second, ..] if first.priority.saturating_mul(2) <= second.priority => {
                Self::High
            }
            _ => Self::Medium,
        }
    }

    /// The name used in the recovery protocol.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Confidence, Correction};

    fn correction(priority: i32) -> Correction {
        Correction::new("cmd", priority, "test")
    }

    #[test]
    fn rates_lists() {
        assert_eq!(Confidence::assess(&[]), Confidence::Low);
        assert_eq!(Confidence::assess(&[correction(1000)]), Confidence::High);
        assert_eq!(
            Confidence::assess(&[correction(1000), correction(2000)]),
            Confidence::High
        );
        assert_eq!(
            Confidence::assess(&[correction(1000), correction(1500)]),
            Confidence::Medium
        );
        assert_eq!(
            Confidence::assess(&[correction(1000), correction(1000), correction(2000)]),
            Confidence::Medium
        );
    }

    #[test]
    fn names_the_levels() {
        assert_eq!(Confidence::High.as_str(), "high");
        assert_eq!(Confidence::Medium.as_str(), "medium");
        assert_eq!(Confidence::Low.as_str(), "low");
    }
}
