//! User rules written in TOML.

use no_core::rule::DEFAULT_PRIORITY;
use no_core::{Command, Context, Rule};
use serde::Deserialize;

/// A rule file as written by a user.
#[derive(Debug, Deserialize)]
pub struct RuleFile {
    /// Unique rule name.
    pub name: String,
    /// Lower values are tried first.
    #[serde(default = "default_priority")]
    pub priority: i32,
    /// Whether the rule needs captured output.
    #[serde(default = "default_true")]
    pub requires_output: bool,
    /// Whether the rule runs without explicit configuration.
    #[serde(default = "default_true")]
    pub enabled_by_default: bool,
    /// The conditions the rule needs.
    #[serde(rename = "match")]
    pub matching: Conditions,
    /// The suggested commands.
    #[serde(default)]
    pub suggest: Vec<Suggest>,
}

/// The conditions a rule needs.
#[derive(Debug, Default, Deserialize)]
pub struct Conditions {
    /// Program names, any of which must be the first word.
    #[serde(default)]
    pub app: Vec<String>,
    /// Substrings that must all appear in the output, case insensitive.
    #[serde(default)]
    pub error: Vec<String>,
    /// A substring that must appear in the command.
    #[serde(default)]
    pub script_contains: Option<String>,
}

/// One suggested command template.
#[derive(Debug, Deserialize)]
pub struct Suggest {
    /// The command to suggest, with `{command}`, `{program}` and `{args}`.
    pub run: String,
}

/// A rule ready to be evaluated.
#[derive(Debug)]
pub struct CompiledRule {
    name: String,
    priority: i32,
    requires_output: bool,
    enabled_by_default: bool,
    app: Vec<String>,
    error: Vec<String>,
    script_contains: Option<String>,
    suggestions: Vec<String>,
}

/// Errors from parsing a rule file.
#[derive(Debug)]
pub enum RuleError {
    /// The TOML is invalid.
    Toml(toml::de::Error),
    /// A required field is missing or empty.
    Invalid(String),
}

impl std::fmt::Display for RuleError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Toml(error) => write!(formatter, "invalid rule TOML: {error}"),
            Self::Invalid(message) => write!(formatter, "invalid rule: {message}"),
        }
    }
}

impl std::error::Error for RuleError {}

impl From<toml::de::Error> for RuleError {
    fn from(error: toml::de::Error) -> Self {
        Self::Toml(error)
    }
}

fn default_priority() -> i32 {
    DEFAULT_PRIORITY
}

fn default_true() -> bool {
    true
}

/// Parses and validates a rule file.
///
/// # Errors
///
/// Returns an error when the TOML is invalid, the name is empty or there is
/// no non empty suggestion.
pub fn parse(text: &str) -> Result<CompiledRule, RuleError> {
    CompiledRule::new(toml::from_str(text)?)
}

impl CompiledRule {
    fn new(file: RuleFile) -> Result<Self, RuleError> {
        if file.name.trim().is_empty() {
            return Err(RuleError::Invalid(String::from("the name is empty")));
        }
        let suggestions: Vec<String> = file
            .suggest
            .into_iter()
            .map(|suggest| suggest.run)
            .filter(|run| !run.trim().is_empty())
            .collect();
        if suggestions.is_empty() {
            return Err(RuleError::Invalid(format!(
                "{} has no suggestions",
                file.name
            )));
        }

        Ok(Self {
            name: file.name,
            priority: file.priority,
            requires_output: file.requires_output,
            enabled_by_default: file.enabled_by_default,
            app: file.matching.app,
            error: file
                .matching
                .error
                .into_iter()
                .map(|pattern| pattern.to_lowercase())
                .collect(),
            script_contains: file.matching.script_contains,
            suggestions,
        })
    }
}

impl Rule for CompiledRule {
    fn name(&self) -> &str {
        &self.name
    }

    fn priority(&self) -> i32 {
        self.priority
    }

    fn enabled_by_default(&self) -> bool {
        self.enabled_by_default
    }

    fn requires_output(&self) -> bool {
        self.requires_output
    }

    fn matches(&self, command: &Command, _: &Context) -> bool {
        if !self.app.is_empty() {
            let program = command
                .first_part()
                .map(|part| part.rsplit(['/', '\\']).next().unwrap_or(part));
            if !program.is_some_and(|program| self.app.iter().any(|app| app == program)) {
                return false;
            }
        }
        if let Some(needle) = &self.script_contains
            && !command.script.contains(needle)
        {
            return false;
        }
        let output = command.output.as_deref().unwrap_or_default().to_lowercase();
        self.error.iter().all(|pattern| output.contains(pattern))
    }

    fn corrections(&self, command: &Command, _: &Context) -> Vec<String> {
        self.suggestions
            .iter()
            .map(|template| expand(template, command))
            .collect()
    }
}

/// Expands `{command}`, `{program}` and `{args}` in a template. Unknown
/// placeholders are kept as written.
#[must_use]
pub fn expand(template: &str, command: &Command) -> String {
    let mut result = String::new();
    let mut rest = template;

    while let Some(start) = rest.find('{') {
        result.push_str(&rest[..start]);
        let after = &rest[start..];
        let Some(end) = after.find('}') else {
            result.push_str(after);
            return result;
        };
        match &after[1..end] {
            "command" => result.push_str(&command.script),
            "program" => result.push_str(command.first_part().unwrap_or_default()),
            "args" => result.push_str(
                &command
                    .parts
                    .iter()
                    .skip(1)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(" "),
            ),
            _ => result.push_str(&after[..=end]),
        }
        rest = &after[end + 1..];
    }

    result.push_str(rest);
    result
}

#[cfg(test)]
mod tests {
    use no_core::Rule;

    use super::{RuleError, expand, parse};
    use crate::test_support::{TestContext, command, context_with};

    const SAMPLE: &str = r#"
name = "docker_sudo"
[match]
app = ["docker"]
error = ["permission denied"]

[[suggest]]
run = "sudo {command}"

[[suggest]]
run = "{program} --help"
"#;

    #[test]
    fn parses_defaults() {
        let rule = parse(SAMPLE).unwrap();
        assert_eq!(rule.name(), "docker_sudo");
        assert_eq!(rule.priority(), 1000);
        assert!(rule.requires_output());
        assert!(rule.enabled_by_default());
    }

    #[test]
    fn reads_explicit_fields() {
        let rule = parse(
            "name = \"x\"\npriority = 5\nrequires_output = false\nenabled_by_default = false\n[match]\n[[suggest]]\nrun = \"ls\"\n",
        )
        .unwrap();
        assert_eq!(rule.priority(), 5);
        assert!(!rule.requires_output());
        assert!(!rule.enabled_by_default());
    }

    #[test]
    fn rejects_broken_files() {
        assert!(matches!(parse("not toml"), Err(RuleError::Toml(_))));
        assert!(matches!(
            parse("name = \"\"\n[match]\n[[suggest]]\nrun = \"ls\""),
            Err(RuleError::Invalid(_))
        ));
        assert!(matches!(
            parse("name = \"x\"\n[match]\n"),
            Err(RuleError::Invalid(_))
        ));
    }

    #[test]
    fn matches_all_conditions() {
        let rule = parse(SAMPLE).unwrap();
        context_with(&TestContext::default(), |context| {
            assert!(rule.matches(&command("docker build .", "permission denied"), context));
            assert!(rule.matches(&command("docker build .", "Permission Denied"), context));
            assert!(!rule.matches(&command("docker build .", "all good"), context));
            assert!(!rule.matches(&command("podman build .", "permission denied"), context));
        });
    }

    #[test]
    fn expands_templates() {
        let command = command("git psuh origin", "");
        assert_eq!(expand("sudo {command}", &command), "sudo git psuh origin");
        assert_eq!(expand("{program} {args}", &command), "git psuh origin");
        assert_eq!(expand("{unknown}", &command), "{unknown}");
        assert_eq!(
            expand("{command} {args}", &command),
            "git psuh origin psuh origin"
        );
        assert_eq!(expand("plain", &command), "plain");
    }
}
