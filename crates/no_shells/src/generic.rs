use crate::shell::{Integration, Shell};

/// Fallback integration for unsupported shells.
pub struct Generic;

impl Shell for Generic {
    fn name(&self) -> &'static str {
        "generic"
    }

    fn split(&self, script: &str) -> Vec<String> {
        crate::posix::split(script)
    }

    fn quote(&self, value: &str) -> String {
        crate::posix::quote(value)
    }

    fn and(&self, left: &str, right: &str) -> String {
        format!("{left} && {right}")
    }
}

impl Integration for Generic {
    fn init_script(&self, _binary: &str, _alias: &str, _alter_history: bool) -> String {
        String::from(
            "no: this shell is not supported yet\n\
             no: supported shells are bash, zsh and fish\n",
        )
    }

    fn inline_script(&self, _binary: &str) -> String {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::Generic;
    use crate::shell::{Integration, Shell};

    #[test]
    fn splits_and_quotes_like_posix() {
        assert_eq!(Generic.split("echo 'a b'"), vec!["echo", "a b"]);
        assert_eq!(Generic.quote("a b"), "'a b'");
        assert_eq!(Generic.and("one", "two"), "one && two");
    }

    #[test]
    fn reports_unsupported_shells() {
        let script = Generic.init_script("no", "no", true);
        assert!(script.contains("not supported"));
        assert_eq!(Generic.inline_script("no"), "");
        assert!(
            Generic
                .recovery_script("no", "no", &crate::keys::KeySequence::default())
                .is_none()
        );
        assert!(Generic.cnf_script("no", "no").is_none());
    }
}
