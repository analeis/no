use std::sync::OnceLock;

/// Command history that rules can search.
pub trait History {
    /// Returns the recorded command lines.
    fn lines(&self) -> &[String];
}

/// Computes a filtered history once per invocation.
#[derive(Default)]
pub struct HistoryCache {
    valid: OnceLock<Vec<String>>,
}

impl HistoryCache {
    /// Returns the cached value, computing it on first use.
    pub fn valid(&self, compute: impl FnOnce() -> Vec<String>) -> &[String] {
        self.valid.get_or_init(compute)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::HistoryCache;

    #[test]
    fn computes_once() {
        let cache = HistoryCache::default();
        let calls = Cell::new(0);
        let compute = || {
            calls.set(calls.get() + 1);
            vec![String::from("ls")]
        };

        assert_eq!(cache.valid(compute), ["ls"]);
        assert_eq!(cache.valid(|| panic!("recomputed")), ["ls"]);
        assert_eq!(calls.get(), 1);
    }
}
