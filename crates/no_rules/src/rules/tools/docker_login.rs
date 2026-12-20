//! Logs in before a denied docker command.

use no_core::{Command, Context, RuleDef};

use crate::support::is_app;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("docker_login", 1000, true, true, matches, corrections);

fn matches(command: &Command, _: &Context) -> bool {
    is_app(command, &["docker"])
        && command.output.as_deref().is_some_and(|output| {
            output.contains("access denied") && output.contains("may require 'docker login'")
        })
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    vec![context.shell.and("docker login", &command.script)]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    const BUILD: &str = "\n    Sending build context to Docker daemon  118.8kB\nStep 1/6 : FROM foo/bar:fdb7c6d\npull access denied for foo/bar, repository does not exist or may require 'docker login'\n";
    const PUSH: &str = "\n    The push refers to repository [artifactory:9090/foo/bar]\npush access denied for foo/bar, repository does not exist or may require 'docker login'\n";
    const SUCCESS: &str = "\n    docker push artifactory:9090/foo/bar:fdb7c6d\nThe push refers to repository [artifactory:9090/foo/bar]\n9c29c7ad209d: Preparing\n71f3ad53dfe0: Pushed\ncb95fa0faeb1: Layer already exists\n";

    #[test]
    fn matches_access_denied() {
        with_context(|context| {
            assert!(matches(
                &command("docker build -t artifactory:9090/foo/bar:fdb7c6d .", BUILD),
                context
            ));
            assert!(matches(
                &command("docker push artifactory:9090/foo/bar:fdb7c6d", PUSH),
                context
            ));
        });
    }

    #[test]
    fn ignores_successful_pushes() {
        with_context(|context| {
            assert!(!matches(
                &command("docker push artifactory:9090/foo/bar:fdb7c6d", SUCCESS),
                context
            ));
            assert!(!matches(&command("ls", BUILD), context));
        });
    }

    #[test]
    fn logs_in_first() {
        with_context(|context| {
            assert_eq!(
                corrections(
                    &command("docker build -t artifactory:9090/foo/bar:fdb7c6d .", ""),
                    context
                ),
                vec!["docker login && docker build -t artifactory:9090/foo/bar:fdb7c6d ."]
            );
            assert_eq!(
                corrections(
                    &command("docker push artifactory:9090/foo/bar:fdb7c6d", ""),
                    context
                ),
                vec!["docker login && docker push artifactory:9090/foo/bar:fdb7c6d"]
            );
        });
    }
}
