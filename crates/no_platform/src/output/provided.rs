use super::request::OutputRequest;
use super::source::OutputSource;

/// Uses an error message that the shell already captured.
pub struct Provided;

impl OutputSource for Provided {
    fn output(&self, _: &OutputRequest) -> Option<String> {
        provided(std::env::var("NO_ERROR_MSG").ok())
    }
}

fn provided(value: Option<String>) -> Option<String> {
    value.filter(|value| !value.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::provided;

    #[test]
    fn provided_ignores_blank_values() {
        assert_eq!(provided(Some(String::from("  "))), None);
        assert_eq!(provided(None), None);
        assert_eq!(
            provided(Some(String::from("permission denied"))),
            Some(String::from("permission denied"))
        );
    }
}
