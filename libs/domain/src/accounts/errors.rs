#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CreateAccountError {
    EmptyName,
    UnknownKind,
    UnsupportedCurrency,
    AlreadyExists,
    Rejected(String),
    Unavailable,
}
