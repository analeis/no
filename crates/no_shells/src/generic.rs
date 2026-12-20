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
        shell_words::quote(value).into_owned()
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
    use crate::shell::Integration;

    #[test]
    fn reports_unsupported_shells() {
        let script = Generic.init_script("no", "no", true);
        assert!(script.contains("not supported"));
        assert_eq!(Generic.inline_script("no"), "");
    }
}
