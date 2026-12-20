use super::request::OutputRequest;

/// A way of obtaining the output of a command that failed.
pub trait OutputSource {
    #[must_use]
    fn output(&self, request: &OutputRequest) -> Option<String>;
}

/// Tries each source in order and returns the first output.
pub struct OutputChain {
    sources: Vec<Box<dyn OutputSource>>,
}

impl OutputChain {
    #[must_use]
    pub fn new(sources: Vec<Box<dyn OutputSource>>) -> Self {
        Self { sources }
    }

    #[must_use]
    pub fn output(&self, request: &OutputRequest) -> Option<String> {
        self.sources
            .iter()
            .find_map(|source| source.output(request))
    }
}

#[cfg(test)]
mod tests {
    use super::{OutputChain, OutputSource};
    use crate::output::OutputRequest;
    use crate::output::test_support::request;

    struct Fixed(Option<&'static str>);

    impl OutputSource for Fixed {
        fn output(&self, _: &OutputRequest) -> Option<String> {
            self.0.map(String::from)
        }
    }

    #[test]
    fn chain_returns_the_first_output() {
        let chain = OutputChain::new(vec![
            Box::new(Fixed(None)),
            Box::new(Fixed(Some("first"))),
            Box::new(Fixed(Some("second"))),
        ]);
        assert_eq!(chain.output(&request()), Some(String::from("first")));
    }

    #[test]
    fn chain_can_be_empty() {
        let chain = OutputChain::new(vec![Box::new(Fixed(None))]);
        assert_eq!(chain.output(&request()), None);
    }
}
