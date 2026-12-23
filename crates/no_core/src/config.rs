use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use crate::Rule;

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
/// The complete configuration.
pub struct Config {
    /// Rule selection and priorities.
    pub rules: Rules,
    /// General behavior.
    pub general: General,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default)]
/// Rule selection and priorities.
pub struct Rules {
    /// Rules to enable, or `*` for all defaults.
    pub enabled: Vec<String>,
    /// Rules to disable.
    pub excluded: Vec<String>,
    /// Priority overrides by rule name.
    pub priority: BTreeMap<String, i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default)]
/// General behavior.
pub struct General {
    /// Whether to ask before running a correction.
    pub require_confirmation: bool,
    /// Seconds to wait for a command output.
    pub wait_command: u64,
    /// Seconds to wait for a slow command output.
    pub wait_slow_command: u64,
    /// Commands that get the slow timeout.
    pub slow_commands: Vec<String>,
    /// Commands that are never rerun.
    pub blocking_commands: Vec<String>,
    /// How many history lines to read.
    pub history_limit: Option<usize>,
    /// Whether to add corrections to the shell history.
    pub alter_history: bool,
    /// Whether to drop corrections that cannot run.
    pub validate: bool,
    /// Maximum number of close matches per rule.
    pub num_close_matches: usize,
    /// Environment variables for reruns.
    pub env: BTreeMap<String, String>,
}

#[derive(Debug, thiserror::Error)]
/// Errors from loading configuration.
pub enum ConfigError {
    #[error("could not read the configuration: {0}")]
    /// The configuration file could not be read.
    Io(#[from] std::io::Error),
    #[error("could not parse the configuration: {0}")]
    /// The configuration file is not valid TOML.
    Parse(#[from] toml::de::Error),
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            enabled: vec![String::from("*")],
            excluded: Vec::new(),
            priority: BTreeMap::new(),
        }
    }
}

impl Default for General {
    fn default() -> Self {
        Self {
            require_confirmation: true,
            wait_command: 3,
            wait_slow_command: 15,
            slow_commands: vec![
                String::from("lein"),
                String::from("react-native"),
                String::from("gradle"),
                String::from("./gradlew"),
                String::from("vagrant"),
            ],
            blocking_commands: Vec::new(),
            history_limit: Some(1000),
            alter_history: true,
            validate: true,
            num_close_matches: 3,
            env: BTreeMap::from([
                (String::from("LC_ALL"), String::from("C")),
                (String::from("LANG"), String::from("C")),
                (String::from("GIT_TRACE"), String::from("1")),
            ]),
        }
    }
}

impl Config {
    /// Loads the configuration from `path`, or returns the defaults when the
    /// path is absent. Environment variables are applied afterwards.
    ///
    /// # Errors
    ///
    /// Returns an error when the file cannot be read or parsed.
    pub fn load(path: Option<&Path>) -> Result<Self, ConfigError> {
        let mut config = match path {
            Some(path) if path.exists() => Self::from_toml(&std::fs::read_to_string(path)?)?,
            _ => Self::default(),
        };
        config.apply_env();
        Ok(config)
    }

    /// # Errors
    ///
    /// Returns an error when the TOML is invalid.
    pub fn from_toml(text: &str) -> Result<Self, ConfigError> {
        let mut config: Self = toml::from_str(text)?;
        for (key, value) in General::default().env {
            config.general.env.entry(key).or_insert(value);
        }
        Ok(config)
    }

    /// Applies the `NO_*` environment overrides.
    pub fn apply_env(&mut self) {
        self.apply_env_pairs(std::env::vars());
    }

    /// Applies overrides from an iterator of variables.
    pub fn apply_env_pairs<I>(&mut self, pairs: I)
    where
        I: IntoIterator<Item = (String, String)>,
    {
        for (key, value) in pairs {
            match key.as_str() {
                "NO_RULES" => self.rules.enabled = split_list(&value),
                "NO_EXCLUDE_RULES" => self.rules.excluded = split_list(&value),
                "NO_REQUIRE_CONFIRMATION" => {
                    if let Ok(flag) = value.parse() {
                        self.general.require_confirmation = flag;
                    }
                }
                "NO_WAIT_COMMAND" => {
                    if let Ok(seconds) = value.parse() {
                        self.general.wait_command = seconds;
                    }
                }
                "NO_WAIT_SLOW_COMMAND" => {
                    if let Ok(seconds) = value.parse() {
                        self.general.wait_slow_command = seconds;
                    }
                }
                "NO_SLOW_COMMANDS" => self.general.slow_commands = split_list(&value),
                "NO_BLOCKING_COMMANDS" => self.general.blocking_commands = split_list(&value),
                "NO_VALIDATE" => {
                    if let Ok(flag) = value.parse() {
                        self.general.validate = flag;
                    }
                }
                "NO_NUM_CLOSE_MATCHES" => {
                    if let Ok(limit) = value.parse() {
                        self.general.num_close_matches = limit;
                    }
                }
                "NO_HISTORY_LIMIT" => {
                    if let Ok(limit) = value.parse() {
                        self.general.history_limit = Some(limit);
                    }
                }
                _ => {}
            }
        }
    }

    /// Returns the effective history limit, where `0` means unlimited.
    #[must_use]
    pub fn history_limit(&self) -> Option<usize> {
        self.general.history_limit.filter(|limit| *limit > 0)
    }

    /// Returns true when the rule is enabled by the configuration.
    #[must_use]
    pub fn is_rule_enabled(&self, rule: &dyn Rule) -> bool {
        if self.rules.excluded.iter().any(|name| name == rule.name()) {
            return false;
        }
        let all = self.rules.enabled.iter().any(|name| name == "*");
        let named = self.rules.enabled.iter().any(|name| name == rule.name());
        named || (all && rule.enabled_by_default())
    }

    #[must_use]
    /// Returns the configured priority for a rule.
    pub fn priority(&self, rule: &dyn Rule) -> i32 {
        self.rules
            .priority
            .get(rule.name())
            .copied()
            .unwrap_or(rule.priority())
    }
}

fn split_list(value: &str) -> Vec<String> {
    value
        .split(':')
        .filter(|part| !part.is_empty())
        .map(String::from)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::Config;
    use crate::{Rule, RuleDef};

    fn rule(name: &'static str) -> RuleDef {
        fn matches(_: &crate::Command, _: &crate::Context) -> bool {
            true
        }
        fn corrections(_: &crate::Command, _: &crate::Context) -> Vec<String> {
            Vec::new()
        }
        RuleDef::new(name, 1000, true, true, matches, corrections)
    }

    #[test]
    fn defaults_match_the_documented_values() {
        let config = Config::default();
        assert!(config.general.require_confirmation);
        assert_eq!(config.general.wait_command, 3);
        assert_eq!(config.general.wait_slow_command, 15);
        assert_eq!(config.history_limit(), Some(1000));
        assert_eq!(config.general.slow_commands[0], "lein");
        assert_eq!(config.general.blocking_commands, Vec::<String>::new());
        assert_eq!(
            config.general.env.get("LC_ALL").map(String::as_str),
            Some("C")
        );
        assert_eq!(
            config.general.env.get("GIT_TRACE").map(String::as_str),
            Some("1")
        );
        assert!(config.general.alter_history);
        assert!(config.general.validate);
        assert_eq!(config.rules.enabled, vec!["*"]);
        assert_eq!(config.rules.excluded, Vec::<String>::new());
    }

    #[test]
    fn parses_a_partial_file() {
        let config = Config::from_toml(
            r#"
            [rules]
            enabled = ["sudo", "dry"]
            excluded = ["dry"]

            [general]
            wait_command = 7

            [general.env]
            LC_ALL = "en_US.UTF-8"
            "#,
        )
        .unwrap();
        assert_eq!(config.rules.enabled, vec!["sudo", "dry"]);
        assert_eq!(config.general.wait_command, 7);
        assert!(config.general.require_confirmation);
        assert_eq!(
            config.general.env.get("LC_ALL").map(String::as_str),
            Some("en_US.UTF-8")
        );
        assert_eq!(
            config.general.env.get("GIT_TRACE").map(String::as_str),
            Some("1")
        );
    }

    #[test]
    fn environment_overrides_the_file() {
        let mut config = Config::default();
        config.apply_env_pairs(vec![
            ("NO_RULES".into(), "sudo:dry".into()),
            ("NO_EXCLUDE_RULES".into(), "dry".into()),
            ("NO_REQUIRE_CONFIRMATION".into(), "false".into()),
            ("NO_WAIT_COMMAND".into(), "9".into()),
            ("NO_WAIT_SLOW_COMMAND".into(), "21".into()),
            ("NO_SLOW_COMMANDS".into(), "gradle:cargo".into()),
            ("NO_BLOCKING_COMMANDS".into(), "vim:ssh".into()),
            ("NO_HISTORY_LIMIT".into(), "0".into()),
            ("NO_VALIDATE".into(), "false".into()),
        ]);
        assert_eq!(config.rules.enabled, vec!["sudo", "dry"]);
        assert_eq!(config.rules.excluded, vec!["dry"]);
        assert!(!config.general.require_confirmation);
        assert_eq!(config.general.wait_command, 9);
        assert_eq!(config.general.wait_slow_command, 21);
        assert_eq!(config.general.slow_commands, vec!["gradle", "cargo"]);
        assert_eq!(config.general.blocking_commands, vec!["vim", "ssh"]);
        assert_eq!(config.history_limit(), None);
        assert!(!config.general.validate);
    }

    #[test]
    fn enables_rules_by_name_or_default() {
        let mut config = Config::default();
        assert!(config.is_rule_enabled(&rule("sudo") as &dyn Rule));

        config.rules.enabled = vec!["sudo".into()];
        assert!(config.is_rule_enabled(&rule("sudo") as &dyn Rule));
        assert!(!config.is_rule_enabled(&rule("dry") as &dyn Rule));

        config.rules.enabled = vec!["*".into()];
        config.rules.excluded = vec!["sudo".into()];
        assert!(!config.is_rule_enabled(&rule("sudo") as &dyn Rule));
    }

    #[test]
    fn priority_can_be_overridden() {
        let mut config = Config::default();
        config.rules.priority.insert("sudo".into(), 10);
        assert_eq!(config.priority(&rule("sudo") as &dyn Rule), 10);
        assert_eq!(config.priority(&rule("dry") as &dyn Rule), 1000);
    }
}
