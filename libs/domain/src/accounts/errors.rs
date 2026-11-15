use crate::RepositoryError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CreateAccountError {
    EmptyName,
    UnknownKind,
    UnsupportedCurrency,
    AlreadyExists,
    Repository(RepositoryError),
}
