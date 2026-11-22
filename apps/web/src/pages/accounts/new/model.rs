use derive_where::derive_where;
use leptos::prelude::*;
use leptos::task::spawn_local;

use forms::{Form, SubmissionError, ValidationError, form};

use domain::accounts::{AccountRepository, CreateAccountError, KindInfo, NewAccount};
use domain::shared::currency::CurrencyInfo;

use crate::shared::lib::Notifier;
use crate::shared::model::AppRoute;
use crate::widgets::header::{BreadcrumbsViewModel, Crumb};

#[derive(Form, Clone, Default, Debug, PartialEq)]
pub struct CreateAccount {
    #[validate(required, max_length = 100)]
    pub name: String,
    #[validate(required)]
    pub kind: String,
    #[validate(required)]
    pub currency: String,
}

impl From<CreateAccount> for NewAccount {
    fn from(account: CreateAccount) -> Self {
        Self {
            name: account.name,
            kind: account.kind,
            currency: account.currency,
        }
    }
}

pub struct CreateAccountViewModelDeps<Repository, Notifications> {
    pub repository: Repository,
    pub currencies: Vec<CurrencyInfo>,
    pub kinds: Vec<KindInfo>,
    pub notifier: Notifications,
    pub breadcrumbs: BreadcrumbsViewModel,
}

#[derive_where(Clone, Copy)]
pub struct CreateAccountViewModel<Repository: AccountRepository + Send + Sync + 'static, Notifications: Notifier> {
    form: CreateAccountForm,
    repository: StoredValue<Repository>,
    currencies: Signal<Vec<CurrencyInfo>>,
    kinds: Signal<Vec<KindInfo>>,
    notifier: Notifications,
}

impl<Repository: AccountRepository + Clone + Send + Sync + 'static, Notifications: Notifier>
    CreateAccountViewModel<Repository, Notifications>
{
    #[must_use]
    pub fn new(deps: CreateAccountViewModelDeps<Repository, Notifications>) -> Self {
        let CreateAccountViewModelDeps {
            repository,
            currencies,
            kinds,
            notifier,
            breadcrumbs,
        } = deps;

        breadcrumbs.set_trail(vec![
            Crumb::link(AppRoute::Accounts.label(), AppRoute::Accounts.path()),
            Crumb::page(AppRoute::NewAccount.label()),
        ]);

        Self {
            form: form(CreateAccount::default()),
            repository: StoredValue::new(repository),
            currencies: Signal::stored(currencies),
            kinds: Signal::stored(kinds),
            notifier,
        }
    }

    #[must_use]
    pub fn form(self) -> CreateAccountForm {
        self.form
    }

    #[must_use]
    pub fn currencies(self) -> Signal<Vec<CurrencyInfo>> {
        self.currencies
    }

    #[must_use]
    pub fn kinds(self) -> Signal<Vec<KindInfo>> {
        self.kinds
    }

    pub fn submit(self) {
        let repository = self.repository.get_value();
        let notifier = self.notifier;
        let form = self.form();

        spawn_local(async move {
            form.submit(|account| async move {
                match repository.create(account.into()).await {
                    Ok(account) => {
                        notifier.success("Account created", &account.name);
                        Ok(())
                    }
                    Err(error) => Err(self.submission_error(error).into_iter().collect()),
                }
            })
            .await;
        });
    }

    fn submission_error(self, error: CreateAccountError) -> Option<SubmissionError> {
        let form = self.form();

        let (field, validation) = match error {
            CreateAccountError::EmptyName => (form.name, ValidationError::Required),
            CreateAccountError::AlreadyExists => (form.name, ValidationError::Custom("An account with this name already exists")),
            CreateAccountError::UnknownKind => (form.kind, ValidationError::Custom("Unknown account kind")),
            CreateAccountError::UnsupportedCurrency => (form.currency, ValidationError::Custom("Unsupported currency")),
            CreateAccountError::Repository(error) => {
                self.notifier.repository_error(&error);
                return None;
            }
        };

        Some(SubmissionError::field(field, validation))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use any_spawner::Executor;
    use std::future::ready;

    use domain::RepositoryError;
    use domain::accounts::{Account, AccountSummary};
    use forms::FieldState;
    use tokio::task::LocalSet;

    use super::*;
    use crate::shared::lib::testing::owner;

    #[derive(Clone, Default)]
    struct FakeRepository {
        created: Arc<Mutex<Vec<NewAccount>>>,
        failure: Option<CreateAccountError>,
    }

    impl AccountRepository for FakeRepository {
        fn create(&self, account: NewAccount) -> impl Future<Output = Result<Account, CreateAccountError>> {
            self.created.lock().unwrap().push(account.clone());
            ready(match self.failure.clone() {
                Some(error) => Err(error),
                None => Ok(Account {
                    id: "1".to_owned(),
                    name: account.name,
                    kind: account.kind,
                    currency: account.currency,
                }),
            })
        }

        fn kinds(&self) -> impl Future<Output = Result<Vec<KindInfo>, RepositoryError>> {
            ready(Ok(kinds()))
        }

        fn list(&self) -> impl Future<Output = Result<Vec<AccountSummary>, RepositoryError>> {
            ready(Ok(Vec::new()))
        }
    }

    #[derive(Clone, Copy)]
    struct FakeNotifier {
        successes: RwSignal<Vec<String>>,
        errors: RwSignal<Vec<String>>,
    }

    impl FakeNotifier {
        fn new() -> Self {
            Self {
                successes: RwSignal::new(Vec::new()),
                errors: RwSignal::new(Vec::new()),
            }
        }
    }

    impl Notifier for FakeNotifier {
        fn success(self, title: &str, _description: &str) {
            self.successes.update(|successes| successes.push(title.to_owned()));
        }

        fn error(self, title: &str, _description: &str) {
            self.errors.update(|errors| errors.push(title.to_owned()));
        }
    }

    type Deps = CreateAccountViewModelDeps<FakeRepository, FakeNotifier>;

    impl Default for Deps {
        fn default() -> Self {
            Self {
                repository: FakeRepository::default(),
                currencies: currencies(),
                kinds: kinds(),
                notifier: FakeNotifier::new(),
                breadcrumbs: BreadcrumbsViewModel::new(),
            }
        }
    }

    fn fill(model: &CreateAccountViewModel<FakeRepository, FakeNotifier>) {
        model.form().name.set("Cash".to_owned());
        model.form().kind.set("cash".to_owned());
        model.form().currency.set("EUR".to_owned());
    }

    fn currencies() -> Vec<CurrencyInfo> {
        vec![CurrencyInfo::new("EUR", "Euro"), CurrencyInfo::new("USD", "US Dollar")]
    }

    fn kinds() -> Vec<KindInfo> {
        vec![KindInfo::new("cash", "Cash"), KindInfo::new("ewallet", "E-Wallet")]
    }

    async fn settle() {
        for _ in 0..10 {
            Executor::tick().await;
        }
    }

    async fn run(test: impl AsyncFnOnce()) {
        let _ = Executor::init_tokio();
        let _owner = owner();
        LocalSet::new().run_until(test()).await;
    }

    #[test]
    fn sets_breadcrumbs() {
        let _owner = owner();
        let breadcrumbs = BreadcrumbsViewModel::new();

        let _model = CreateAccountViewModel::new(Deps {
            breadcrumbs,
            ..Deps::default()
        });

        let labels: Vec<String> = breadcrumbs.trail().into_iter().map(|crumb| crumb.label).collect();
        assert_eq!(labels, ["Accounts", "New account"]);
    }

    #[tokio::test]
    async fn empty_form_is_not_submitted() {
        run(async || {
            let repository = FakeRepository::default();
            let model = CreateAccountViewModel::new(Deps {
                repository: repository.clone(),
                ..Deps::default()
            });

            model.submit();
            settle().await;

            assert!(repository.created.lock().unwrap().is_empty());
            assert!(model.form().name.touched());
        })
        .await;
    }

    #[tokio::test]
    async fn filled_form_creates_account() {
        run(async || {
            let repository = FakeRepository::default();
            let notifier = FakeNotifier::new();
            let model = CreateAccountViewModel::new(Deps {
                repository: repository.clone(),
                notifier,
                ..Deps::default()
            });
            fill(&model);

            model.submit();
            settle().await;

            assert!(!model.form().submitting());
            assert_eq!(notifier.successes.get_untracked(), vec!["Account created".to_owned()]);
            assert_eq!(
                *repository.created.lock().unwrap(),
                vec![NewAccount {
                    name: "Cash".to_owned(),
                    kind: "cash".to_owned(),
                    currency: "EUR".to_owned(),
                }]
            );
        })
        .await;
    }

    #[tokio::test]
    async fn existing_name_lands_on_name_field() {
        run(async || {
            let model = CreateAccountViewModel::new(Deps {
                repository: FakeRepository {
                    failure: Some(CreateAccountError::AlreadyExists),
                    ..FakeRepository::default()
                },
                ..Deps::default()
            });
            fill(&model);

            model.submit();
            settle().await;

            assert!(model.form().invalid());
            assert_eq!(
                model.form().name.errors(),
                vec![ValidationError::Custom("An account with this name already exists")]
            );
            assert_eq!(model.form().errors(), Vec::<ValidationError>::new());
        })
        .await;
    }

    #[tokio::test]
    async fn storage_failure_notifies_without_form_errors() {
        run(async || {
            let notifier = FakeNotifier::new();
            let model = CreateAccountViewModel::new(Deps {
                repository: FakeRepository {
                    failure: Some(CreateAccountError::Repository(RepositoryError::Storage(Arc::from(Box::<
                        dyn std::error::Error + Send + Sync,
                    >::from(
                        "boom"
                    ))))),
                    ..FakeRepository::default()
                },
                notifier,
                ..Deps::default()
            });
            fill(&model);

            model.submit();
            settle().await;

            assert_eq!(notifier.errors.get_untracked(), vec!["Something went wrong".to_owned()]);
            assert_eq!(model.form().errors(), Vec::<ValidationError>::new());
        })
        .await;
    }

    #[tokio::test]
    async fn unavailable_service_notifies_without_form_errors() {
        run(async || {
            let notifier = FakeNotifier::new();
            let model = CreateAccountViewModel::new(Deps {
                repository: FakeRepository {
                    failure: Some(CreateAccountError::Repository(RepositoryError::Unavailable)),
                    ..FakeRepository::default()
                },
                notifier,
                ..Deps::default()
            });
            fill(&model);

            model.submit();
            settle().await;

            assert_eq!(notifier.errors.get_untracked(), vec!["Service unavailable".to_owned()]);
            assert_eq!(model.form().errors(), Vec::<ValidationError>::new());
        })
        .await;
    }
}
