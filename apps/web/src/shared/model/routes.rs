use leptos_router::{PartialPathMatch, PathSegment, PossibleRouteMatch, StaticSegment};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AppRoute {
    Home,
    Accounts,
    NewAccount,
    Expenses,
    ExpenseCategories,
    NewExpenseCategory,
}

impl AppRoute {
    const fn segments(self) -> &'static [&'static str] {
        match self {
            Self::Home => &[""],
            Self::Accounts => &["accounts"],
            Self::NewAccount => &["accounts", "new"],
            Self::Expenses => &["expenses"],
            Self::ExpenseCategories => &["expenses", "categories"],
            Self::NewExpenseCategory => &["expenses", "categories", "new"],
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Home => "Overview",
            Self::Accounts => "Accounts",
            Self::NewAccount => "New account",
            Self::Expenses => "Expenses",
            Self::ExpenseCategories => "Categories",
            Self::NewExpenseCategory => "New category",
        }
    }

    #[must_use]
    pub fn path(self) -> String {
        format!("/{}", self.segments().join("/"))
    }
}

impl PossibleRouteMatch for AppRoute {
    fn optional(&self) -> bool {
        false
    }

    fn test<'a>(&self, path: &'a str) -> Option<PartialPathMatch<'a>> {
        let mut remaining = path;
        for segment in self.segments() {
            remaining = StaticSegment(*segment).test(remaining)?.remaining();
        }
        let matched = &path[..path.len() - remaining.len()];

        Some(PartialPathMatch::new(remaining, Vec::new(), matched))
    }

    fn generate_path(&self, path: &mut Vec<PathSegment>) {
        for segment in self.segments() {
            StaticSegment(*segment).generate_path(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_joins_segments() {
        assert_eq!(AppRoute::Home.path(), "/");
        assert_eq!(AppRoute::NewAccount.path(), "/accounts/new");
    }

    #[test]
    fn matches_its_own_path() {
        let matched = AppRoute::NewAccount.test("/accounts/new");

        assert!(matched.is_some_and(|partial| partial.is_complete()));
    }

    #[test]
    fn does_not_fully_match_parent_path() {
        let matched = AppRoute::Accounts.test("/accounts/new");

        assert!(!matched.is_some_and(|partial| partial.is_complete()));
    }
}
