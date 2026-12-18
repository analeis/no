/// Shell behavior that rules and the command pipeline need.
pub trait Shell: Send + Sync {
    fn name(&self) -> &'static str;
    fn split(&self, script: &str) -> Vec<String>;
    fn quote(&self, value: &str) -> String;
    fn and(&self, left: &str, right: &str) -> String;
    fn app_alias(&self, name: &str) -> String;
}
