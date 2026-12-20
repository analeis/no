/// Command history that rules can search.
pub trait History {
    /// Returns the recorded command lines.
    fn lines(&self) -> &[String];
}
