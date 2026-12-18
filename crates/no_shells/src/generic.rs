use crate::shell::Shell;

pub struct Generic;

impl Shell for Generic {
    fn name(&self) -> &'static str {
        "generic"
    }

    fn split(&self, script: &str) -> Vec<String> {
        match shell_words::split(script) {
            Ok(parts) => parts,
            Err(_) => script.split_whitespace().map(String::from).collect(),
        }
    }

    fn quote(&self, value: &str) -> String {
        shell_words::quote(value).into_owned()
    }

    fn and(&self, left: &str, right: &str) -> String {
        format!("{left} && {right}")
    }

    fn init_script(&self, _binary: &str, _alias: &str) -> String {
        String::from(
            "no: this shell is not supported yet\n\
             no: supported shells are bash and zsh\n",
        )
    }

    fn inline_script(&self, _binary: &str) -> String {
        String::new()
    }
}
