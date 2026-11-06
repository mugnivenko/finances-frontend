#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RepositoryError {
    Unavailable,
    Rejected(String),
}
