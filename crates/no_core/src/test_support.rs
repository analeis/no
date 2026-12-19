use crate::{History, Resolver, Shell};

pub struct TestShell;

impl Shell for TestShell {
    fn name(&self) -> &'static str {
        "test"
    }

    fn split(&self, script: &str) -> Vec<String> {
        script.split_whitespace().map(String::from).collect()
    }

    fn quote(&self, value: &str) -> String {
        value.to_string()
    }

    fn and(&self, left: &str, right: &str) -> String {
        format!("{left} && {right}")
    }

    fn init_script(&self, _binary: &str, _alias: &str, _alter_history: bool) -> String {
        String::new()
    }

    fn inline_script(&self, _binary: &str) -> String {
        String::new()
    }
}

pub struct TestResolver(pub Vec<&'static str>);

impl Resolver for TestResolver {
    fn resolves(&self, command: &str) -> bool {
        self.0.contains(&command)
    }
}

pub struct TestHistory;

impl History for TestHistory {
    fn lines(&self) -> &[String] {
        &[]
    }
}
