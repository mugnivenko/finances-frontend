use leptos::prelude::*;
use strum::{Display, EnumIter};

use domain::RepositoryError;
use domain::accounts::AccountSummary;

use crate::shared::model::AppRoute;
use crate::widgets::header::{BreadcrumbsViewModel, Crumb};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Display, EnumIter)]
pub enum AccountColumn {
    Name,
    Kind,
    Currency,
    Created,
}

impl AccountColumn {
    #[must_use]
    pub fn cell_text(self, account: &AccountSummary) -> String {
        match self {
            Self::Name => account.name().to_owned(),
            Self::Kind => account.kind().label().to_owned(),
            Self::Currency => account.currency().label().to_owned(),
            Self::Created => account.created_at().strftime("%b %d, %Y %H:%M").to_string(),
        }
    }
}

enum Accounts<'a> {
    Loading,
    Loaded(&'a [AccountSummary]),
    Failed(&'a RepositoryError),
}

#[derive(Clone, Copy)]
pub struct AccountsViewModelDeps {
    pub accounts: Signal<Option<Result<Vec<AccountSummary>, RepositoryError>>>,
    pub refetch: Callback<()>,
    pub breadcrumbs: BreadcrumbsViewModel,
}

#[derive(Clone, Copy)]
pub struct AccountsViewModel {
    accounts: Signal<Option<Result<Vec<AccountSummary>, RepositoryError>>>,
    refetch: Callback<()>,
}

impl AccountsViewModel {
    #[must_use]
    pub fn new(deps: AccountsViewModelDeps) -> Self {
        let AccountsViewModelDeps {
            accounts,
            refetch,
            breadcrumbs,
        } = deps;

        breadcrumbs.set_trail(vec![Crumb::page(AppRoute::Accounts.label())]);

        Self { accounts, refetch }
    }

    #[must_use]
    pub fn rows(self) -> Signal<Vec<AccountSummary>> {
        Signal::derive(move || {
            self.with_state(|state| match state {
                Accounts::Loaded(accounts) => accounts.to_vec(),
                Accounts::Loading | Accounts::Failed(_) => Vec::new(),
            })
        })
    }

    #[must_use]
    pub fn is_empty(self) -> Signal<bool> {
        Signal::derive(move || self.with_state(|state| matches!(state, Accounts::Loaded(accounts) if accounts.is_empty())))
    }

    #[must_use]
    pub fn is_failed(self) -> Signal<bool> {
        Signal::derive(move || self.with_state(|state| matches!(state, Accounts::Failed(_))))
    }

    #[must_use]
    pub fn error_message(self) -> Signal<Option<String>> {
        Signal::derive(move || {
            self.with_state(|state| match state {
                Accounts::Failed(RepositoryError::Unavailable) => Some("Couldn't load accounts".to_owned()),
                Accounts::Failed(RepositoryError::Storage(_)) => Some("Something went wrong".to_owned()),
                Accounts::Loading | Accounts::Loaded(_) => None,
            })
        })
    }

    pub fn retry(self) {
        self.refetch.run(());
    }

    fn with_state<T>(self, f: impl FnOnce(Accounts) -> T) -> T {
        self.accounts.with(|result| {
            f(match result {
                None => Accounts::Loading,
                Some(Ok(accounts)) => Accounts::Loaded(accounts),
                Some(Err(error)) => Accounts::Failed(error),
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;

    use domain::accounts::KindInfo;
    use domain::shared::currency::CurrencyInfo;

    use super::*;
    use crate::shared::lib::testing::owner;

    fn account(name: &str, kind: &str, currency: &str, created_at: i64) -> AccountSummary {
        AccountSummary::new(
            name,
            name,
            KindInfo::new(kind, kind),
            CurrencyInfo::new(currency, currency),
            Timestamp::from_second(created_at).unwrap(),
        )
    }

    fn accounts() -> Vec<AccountSummary> {
        vec![
            account("Wallet", "E-Wallet", "Euro", 3),
            account("Cash", "Cash", "US Dollar", 1),
            account("Bank", "Cash", "British Pound", 2),
        ]
    }

    impl Default for AccountsViewModelDeps {
        fn default() -> Self {
            Self {
                accounts: Signal::stored(None),
                refetch: Callback::new(|()| {}),
                breadcrumbs: BreadcrumbsViewModel::new(),
            }
        }
    }

    fn model(state: Option<Result<Vec<AccountSummary>, RepositoryError>>) -> AccountsViewModel {
        AccountsViewModel::new(AccountsViewModelDeps {
            accounts: Signal::stored(state),
            ..AccountsViewModelDeps::default()
        })
    }

    #[test]
    fn sets_breadcrumbs() {
        let _owner = owner();
        let breadcrumbs = BreadcrumbsViewModel::new();

        let _model = AccountsViewModel::new(AccountsViewModelDeps {
            breadcrumbs,
            ..AccountsViewModelDeps::default()
        });

        let labels: Vec<String> = breadcrumbs.trail().into_iter().map(|crumb| crumb.label).collect();
        assert_eq!(labels, ["Accounts"]);
    }

    fn names(model: AccountsViewModel) -> Vec<String> {
        model.rows().get().iter().map(|account| account.name().to_owned()).collect()
    }

    #[test]
    fn keeps_loaded_order() {
        let _owner = owner();
        let model = model(Some(Ok(accounts())));

        assert_eq!(names(model), vec!["Wallet", "Cash", "Bank"]);
        assert!(!model.is_failed().get());
        assert!(!model.is_empty().get());
        assert_eq!(model.error_message().get(), None);
    }

    #[test]
    fn reports_empty_list() {
        let _owner = owner();
        let model = model(Some(Ok(Vec::new())));

        assert!(model.is_empty().get());
        assert_eq!(model.error_message().get(), None);
    }

    #[test]
    fn loading_is_neither_empty_nor_failed() {
        let _owner = owner();
        let model = model(None);

        assert!(!model.is_empty().get());
        assert!(!model.is_failed().get());
        assert_eq!(model.rows().get(), Vec::<AccountSummary>::new());
    }

    #[test]
    fn storage_failure_shows_generic_message() {
        let _owner = owner();
        let model = model(Some(Err(RepositoryError::Storage(std::sync::Arc::from(Box::<
            dyn std::error::Error + Send + Sync,
        >::from("boom"))))));

        assert!(model.is_failed().get());
        assert!(!model.is_empty().get());
        assert_eq!(model.rows().get(), Vec::<AccountSummary>::new());
        assert_eq!(model.error_message().get().as_deref(), Some("Something went wrong"));
    }

    #[test]
    fn unavailable_load_shows_generic_message() {
        let _owner = owner();
        let model = model(Some(Err(RepositoryError::Unavailable)));

        assert!(model.is_failed().get());
        assert_eq!(model.error_message().get().as_deref(), Some("Couldn't load accounts"));
    }

    #[test]
    fn retry_refetches() {
        let _owner = owner();
        let calls = RwSignal::new(0);
        let model = AccountsViewModel::new(AccountsViewModelDeps {
            refetch: Callback::new(move |()| calls.update(|calls| *calls += 1)),
            ..AccountsViewModelDeps::default()
        });

        model.retry();

        assert_eq!(calls.get_untracked(), 1);
    }

    #[test]
    fn formats_cells() {
        let wallet = account("Wallet", "E-Wallet", "Euro", 0);

        assert_eq!(AccountColumn::Name.cell_text(&wallet), "Wallet");
        assert_eq!(AccountColumn::Kind.cell_text(&wallet), "E-Wallet");
        assert_eq!(AccountColumn::Currency.cell_text(&wallet), "Euro");
        assert_eq!(AccountColumn::Created.cell_text(&wallet), "Jan 01, 1970 00:00");
    }
}
