use leptos::prelude::*;
use strum::{Display, EnumIter};

use domain::RepositoryError;
use domain::expenses::categories::ExpenseCategory;

use crate::shared::model::AppRoute;
use crate::widgets::header::{BreadcrumbsViewModel, Crumb};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Display, EnumIter)]
pub enum CategoryColumn {
    Name,
    Description,
    Created,
}

impl CategoryColumn {
    #[must_use]
    pub fn cell_text(self, category: &ExpenseCategory) -> String {
        match self {
            Self::Name => category.name().as_str().to_owned(),
            Self::Description => category.description().as_str().to_owned(),
            Self::Created => category.created_at().strftime("%b %d, %Y %H:%M").to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CategoriesState {
    Loading,
    Empty,
    Loaded(Vec<ExpenseCategory>),
    Failed(RepositoryError),
}

#[derive(Clone, Copy)]
pub struct CategoriesViewModelDeps {
    pub categories: Signal<Option<Result<Vec<ExpenseCategory>, RepositoryError>>>,
    pub refetch: Callback<()>,
    pub breadcrumbs: BreadcrumbsViewModel,
}

#[derive(Clone, Copy)]
pub struct CategoriesViewModel {
    categories: Signal<Option<Result<Vec<ExpenseCategory>, RepositoryError>>>,
    refetch: Callback<()>,
}

impl CategoriesViewModel {
    #[must_use]
    pub fn new(deps: CategoriesViewModelDeps) -> Self {
        let CategoriesViewModelDeps {
            categories,
            refetch,
            breadcrumbs,
        } = deps;

        breadcrumbs.set_trail(vec![
            Crumb::link(AppRoute::Expenses.label(), AppRoute::Expenses.path()),
            Crumb::page(AppRoute::ExpenseCategories.label()),
        ]);

        Self { categories, refetch }
    }

    #[must_use]
    pub fn state(self) -> Signal<CategoriesState> {
        let categories = self.categories;

        Signal::derive(move || {
            categories.with(|result| match result {
                None => CategoriesState::Loading,
                Some(Ok(categories)) if categories.is_empty() => CategoriesState::Empty,
                Some(Ok(categories)) => CategoriesState::Loaded(categories.clone()),
                Some(Err(error)) => CategoriesState::Failed(error.clone()),
            })
        })
    }

    #[must_use]
    pub fn error_message(self) -> Signal<Option<&'static str>> {
        Signal::derive(move || match self.state().get() {
            CategoriesState::Failed(RepositoryError::Unavailable) => Some("Couldn't load categories"),
            CategoriesState::Failed(RepositoryError::Storage(_)) => Some("Something went wrong"),
            CategoriesState::Loading | CategoriesState::Empty | CategoriesState::Loaded(_) => None,
        })
    }

    pub fn retry(self) {
        self.refetch.run(());
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::sync::Arc;

    use jiff::Timestamp;

    use domain::expenses::categories::testing::ExpenseCategoryMother;

    use super::*;
    use crate::shared::lib::testing::owner;

    impl Default for CategoriesViewModelDeps {
        fn default() -> Self {
            Self {
                categories: Signal::stored(None),
                refetch: Callback::new(|()| {}),
                breadcrumbs: BreadcrumbsViewModel::new(),
            }
        }
    }

    fn model(state: Option<Result<Vec<ExpenseCategory>, RepositoryError>>) -> CategoriesViewModel {
        CategoriesViewModel::new(CategoriesViewModelDeps {
            categories: Signal::stored(state),
            ..CategoriesViewModelDeps::default()
        })
    }

    #[test]
    fn sets_breadcrumbs() {
        let _owner = owner();
        let breadcrumbs = BreadcrumbsViewModel::new();

        let _model = CategoriesViewModel::new(CategoriesViewModelDeps {
            breadcrumbs,
            ..CategoriesViewModelDeps::default()
        });

        let labels: Vec<String> = breadcrumbs.trail().into_iter().map(|crumb| crumb.label).collect();
        assert_eq!(labels, ["Expenses", "Categories"]);
    }

    #[test]
    fn loading_until_categories_arrive() {
        let _owner = owner();

        assert_eq!(model(None).state().get(), CategoriesState::Loading);
    }

    #[test]
    fn empty_when_no_categories() {
        let _owner = owner();

        assert_eq!(model(Some(Ok(Vec::new()))).state().get(), CategoriesState::Empty);
    }

    #[test]
    fn loaded_keeps_order() {
        let _owner = owner();
        let categories = vec![
            ExpenseCategoryMother::reconstitute().build(),
            ExpenseCategoryMother::reconstitute().build(),
        ];

        let model = model(Some(Ok(categories.clone())));

        assert_eq!(model.state().get(), CategoriesState::Loaded(categories));
        assert_eq!(model.error_message().get(), None);
    }

    #[test]
    fn unavailable_load_shows_retry_message() {
        let _owner = owner();

        let model = model(Some(Err(RepositoryError::Unavailable)));

        assert_eq!(model.state().get(), CategoriesState::Failed(RepositoryError::Unavailable));
        assert_eq!(model.error_message().get(), Some("Couldn't load categories"));
    }

    #[test]
    fn storage_failure_shows_generic_message() {
        let _owner = owner();
        let cause = Arc::from(Box::<dyn Error + Send + Sync>::from("boom"));

        let model = model(Some(Err(RepositoryError::Storage(cause))));

        assert_eq!(model.error_message().get(), Some("Something went wrong"));
    }

    #[test]
    fn retry_refetches() {
        let _owner = owner();
        let calls = RwSignal::new(0);
        let model = CategoriesViewModel::new(CategoriesViewModelDeps {
            refetch: Callback::new(move |()| calls.update(|calls| *calls += 1)),
            ..CategoriesViewModelDeps::default()
        });

        model.retry();

        assert_eq!(calls.get_untracked(), 1);
    }

    #[test]
    fn formats_cells() {
        let category = ExpenseCategoryMother::reconstitute()
            .created_at(Timestamp::from_second(0).unwrap())
            .build();

        assert_eq!(CategoryColumn::Name.cell_text(&category), category.name().as_str());
        assert_eq!(CategoryColumn::Description.cell_text(&category), category.description().as_str());
        assert_eq!(CategoryColumn::Created.cell_text(&category), "Jan 01, 1970 00:00");
    }
}
