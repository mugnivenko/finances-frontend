#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AppRoute {
    Home,
    Accounts,
}

impl AppRoute {
    #[must_use]
    pub const fn path(self) -> &'static str {
        match self {
            Self::Home => "/",
            Self::Accounts => "/accounts",
        }
    }
}
