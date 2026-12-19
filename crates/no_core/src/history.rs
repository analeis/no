/// Command history that rules can search.
pub trait History {
    fn lines(&self) -> &[String];
}
