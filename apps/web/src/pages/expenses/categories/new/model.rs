use leptos::prelude::*;
use leptos::task::spawn_local;

use derive_where::derive_where;

use forms::{Form, SubmissionError, ValidationError, form};

use domain::expenses::categories::{
    CreateExpenseCategoryError, ExpenseCategoryDescription, ExpenseCategoryDescriptionError, ExpenseCategoryName, ExpenseCategoryNameError,
    ExpenseCategoryRepository, NewExpenseCategory,
};

use crate::shared::lib::{Navigator, Notifier};
use crate::shared::model::AppRoute;
use crate::widgets::header::{BreadcrumbsViewModel, Crumb};

#[derive(Form, Clone, Default, Debug, PartialEq)]
pub struct CreateCategory {
    #[validate(required, max_length = ExpenseCategoryName::MAX_LENGTH)]
    pub name: String,
    #[validate(required, max_length = ExpenseCategoryDescription::MAX_LENGTH)]
    pub description: String,
}

pub struct CreateCategoryViewModelDeps<Repository, Notifications, Navigation> {
    pub repository: Repository,
    pub notifier: Notifications,
    pub navigator: Navigation,
    pub breadcrumbs: BreadcrumbsViewModel,
}

#[derive_where(Clone, Copy)]
pub struct CreateCategoryViewModel<
    Repository: ExpenseCategoryRepository + Send + Sync + 'static,
    Notifications: Notifier,
    Navigation: Navigator,
> {
    form: CreateCategoryForm,
    repository: StoredValue<Repository>,
    notifier: Notifications,
    navigator: Navigation,
}

impl<Repository: ExpenseCategoryRepository + Clone + Send + Sync + 'static, Notifications: Notifier, Navigation: Navigator>
    CreateCategoryViewModel<Repository, Notifications, Navigation>
{
    #[must_use]
    pub fn new(deps: CreateCategoryViewModelDeps<Repository, Notifications, Navigation>) -> Self {
        let CreateCategoryViewModelDeps {
            repository,
            notifier,
            navigator,
            breadcrumbs,
        } = deps;

        breadcrumbs.set_trail(vec![
            Crumb::link(AppRoute::Expenses.label(), AppRoute::Expenses.path()),
            Crumb::link(AppRoute::ExpenseCategories.label(), AppRoute::ExpenseCategories.path()),
            Crumb::page(AppRoute::NewExpenseCategory.label()),
        ]);

        Self {
            form: form(CreateCategory::default()),
            repository: StoredValue::new(repository),
            notifier,
            navigator,
        }
    }

    #[must_use]
    pub fn form(self) -> CreateCategoryForm {
        self.form
    }

    pub fn submit(self) {
        let repository = self.repository.get_value();

        spawn_local(async move {
            self.form
                .submit(|category| async move {
                    let created = match NewExpenseCategory::new(category.name, category.description) {
                        Ok(category) => repository.create(category).await.map_err(|error| vec![error]),
                        Err(errors) => Err(errors),
                    };

                    match created {
                        Ok(_) => {
                            self.navigator.navigate(AppRoute::ExpenseCategories);
                            Ok(())
                        }
                        Err(errors) => Err(errors.into_iter().filter_map(|error| self.submission_error(error)).collect()),
                    }
                })
                .await;
        });
    }

    pub fn cancel(self) {
        self.navigator.navigate(AppRoute::ExpenseCategories);
    }

    fn submission_error(self, error: CreateExpenseCategoryError) -> Option<SubmissionError> {
        let form = self.form();

        let (field, validation) = match error {
            CreateExpenseCategoryError::Name(ExpenseCategoryNameError::Empty) => (form.name, ValidationError::Required),
            CreateExpenseCategoryError::Name(ExpenseCategoryNameError::TooLong) => {
                (form.name, ValidationError::MaxLength(ExpenseCategoryName::MAX_LENGTH))
            }
            CreateExpenseCategoryError::Description(ExpenseCategoryDescriptionError::Empty) => {
                (form.description, ValidationError::Required)
            }
            CreateExpenseCategoryError::Description(ExpenseCategoryDescriptionError::TooLong) => {
                (form.description, ValidationError::MaxLength(ExpenseCategoryDescription::MAX_LENGTH))
            }
            CreateExpenseCategoryError::AlreadyExists => (form.name, ValidationError::Custom("A category with this name already exists")),
            CreateExpenseCategoryError::Repository(error) => {
                self.notifier.repository_error(&error);
                return None;
            }
        };

        Some(SubmissionError::field(field, validation))
    }
}

#[cfg(test)]
mod tests {
    use std::future::ready;
    use std::sync::{Arc, Mutex};

    use tokio::task::LocalSet;

    use any_spawner::Executor;

    use forms::FieldState;

    use domain::RepositoryError;
    use domain::expenses::categories::ExpenseCategory;
    use domain::expenses::categories::testing::ExpenseCategoryMother;

    use crate::shared::lib::testing::owner;

    use super::*;

    #[derive(Clone, Default)]
    struct FakeRepository {
        created: Arc<Mutex<Vec<NewExpenseCategory>>>,
        failure: Option<CreateExpenseCategoryError>,
    }

    impl ExpenseCategoryRepository for FakeRepository {
        fn create(&self, category: NewExpenseCategory) -> impl Future<Output = Result<ExpenseCategory, CreateExpenseCategoryError>> {
            self.created.lock().unwrap().push(category.clone());
            ready(match self.failure.clone() {
                Some(error) => Err(error),
                None => Ok(ExpenseCategoryMother::reconstitute()
                    .name(category.name)
                    .description(category.description)
                    .build()),
            })
        }

        fn list(&self) -> impl Future<Output = Result<Vec<ExpenseCategory>, RepositoryError>> {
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

    #[derive(Clone, Copy)]
    struct FakeNavigator {
        visited: RwSignal<Vec<AppRoute>>,
    }

    impl FakeNavigator {
        fn new() -> Self {
            Self {
                visited: RwSignal::new(Vec::new()),
            }
        }
    }

    impl Navigator for FakeNavigator {
        fn navigate(self, route: AppRoute) {
            self.visited.update(|visited| visited.push(route));
        }
    }

    type Model = CreateCategoryViewModel<FakeRepository, FakeNotifier, FakeNavigator>;
    type Deps = CreateCategoryViewModelDeps<FakeRepository, FakeNotifier, FakeNavigator>;

    impl Default for Deps {
        fn default() -> Self {
            Self {
                repository: FakeRepository::default(),
                notifier: FakeNotifier::new(),
                navigator: FakeNavigator::new(),
                breadcrumbs: BreadcrumbsViewModel::new(),
            }
        }
    }

    fn failing(failure: CreateExpenseCategoryError, notifier: FakeNotifier, navigator: FakeNavigator) -> Model {
        CreateCategoryViewModel::new(Deps {
            repository: FakeRepository {
                failure: Some(failure),
                ..FakeRepository::default()
            },
            notifier,
            navigator,
            ..Deps::default()
        })
    }

    fn fill(model: &Model) -> NewExpenseCategory {
        let category = ExpenseCategoryMother::create().build();
        model.form().name.set(category.name().as_str().to_owned());
        model.form().description.set(category.description().as_str().to_owned());

        NewExpenseCategory {
            name: category.name().clone(),
            description: category.description().clone(),
        }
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

    #[tokio::test]
    async fn empty_form_is_not_submitted() {
        run(async || {
            let repository = FakeRepository::default();
            let model = CreateCategoryViewModel::new(Deps {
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
    async fn filled_form_creates_category_and_returns_to_list() {
        run(async || {
            let repository = FakeRepository::default();
            let notifier = FakeNotifier::new();
            let navigator = FakeNavigator::new();
            let model = CreateCategoryViewModel::new(Deps {
                repository: repository.clone(),
                notifier,
                navigator,
                ..Deps::default()
            });
            let category = fill(&model);

            model.submit();
            settle().await;

            assert_eq!(*repository.created.lock().unwrap(), vec![category]);
            assert_eq!(notifier.errors.get_untracked(), Vec::<String>::new());
            assert!(navigator.visited.get_untracked() == vec![AppRoute::ExpenseCategories]);
        })
        .await;
    }

    #[tokio::test]
    async fn name_failure_lands_on_name_field() {
        run(async || {
            let navigator = FakeNavigator::new();
            let model = failing(
                CreateExpenseCategoryError::Name(ExpenseCategoryNameError::TooLong),
                FakeNotifier::new(),
                navigator,
            );
            fill(&model);

            model.submit();
            settle().await;

            assert_eq!(
                model.form().name.errors(),
                vec![ValidationError::MaxLength(ExpenseCategoryName::MAX_LENGTH)]
            );
            assert!(navigator.visited.get_untracked().is_empty());
        })
        .await;
    }

    #[tokio::test]
    async fn taken_name_lands_on_name_field() {
        run(async || {
            let model = failing(CreateExpenseCategoryError::AlreadyExists, FakeNotifier::new(), FakeNavigator::new());
            fill(&model);

            model.submit();
            settle().await;

            assert_eq!(
                model.form().name.errors(),
                vec![ValidationError::Custom("A category with this name already exists")]
            );
        })
        .await;
    }

    #[tokio::test]
    async fn description_failure_lands_on_description_field() {
        run(async || {
            let model = failing(
                CreateExpenseCategoryError::Description(ExpenseCategoryDescriptionError::Empty),
                FakeNotifier::new(),
                FakeNavigator::new(),
            );
            fill(&model);

            model.submit();
            settle().await;

            assert_eq!(model.form().description.errors(), vec![ValidationError::Required]);
        })
        .await;
    }

    #[tokio::test]
    async fn storage_failure_notifies_without_form_errors() {
        run(async || {
            let notifier = FakeNotifier::new();
            let model = failing(
                CreateExpenseCategoryError::Repository(RepositoryError::Storage(Arc::from(
                    Box::<dyn std::error::Error + Send + Sync>::from("boom"),
                ))),
                notifier,
                FakeNavigator::new(),
            );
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
            let model = failing(
                CreateExpenseCategoryError::Repository(RepositoryError::Unavailable),
                notifier,
                FakeNavigator::new(),
            );
            fill(&model);

            model.submit();
            settle().await;

            assert_eq!(notifier.errors.get_untracked(), vec!["Service unavailable".to_owned()]);
            assert_eq!(model.form().errors(), Vec::<ValidationError>::new());
        })
        .await;
    }

    #[test]
    fn cancel_navigates_to_categories() {
        let _owner = owner();
        let navigator = FakeNavigator::new();
        let model = CreateCategoryViewModel::new(Deps {
            navigator,
            ..Deps::default()
        });

        model.cancel();

        assert!(navigator.visited.get_untracked() == vec![AppRoute::ExpenseCategories]);
    }

    #[test]
    fn sets_breadcrumbs() {
        let _owner = owner();
        let breadcrumbs = BreadcrumbsViewModel::new();

        let _model = CreateCategoryViewModel::new(Deps {
            breadcrumbs,
            ..Deps::default()
        });

        let labels: Vec<String> = breadcrumbs.trail().into_iter().map(|crumb| crumb.label).collect();
        assert_eq!(labels, ["Expenses", "Categories", "New category"]);
    }
}
