use leptos::prelude::*;

use domain::expenses::categories::ExpenseCategoryRepository;

use crate::shared::lib::{Navigator, Notifier};
use crate::shared::model::AppRoute;

use super::CreateCategoryViewModel;

use super::components::{CategoryForm, NewCategoryBreadcrumbs};

#[component]
pub fn NewCategoryPage<
    Repository: ExpenseCategoryRepository + Clone + Send + Sync + 'static,
    Notifications: Notifier,
    Navigation: Navigator + Send + Sync,
>(
    model: CreateCategoryViewModel<Repository, Notifications, Navigation>,
) -> impl IntoView {
    view! {
        <NewCategoryBreadcrumbs />
        <h1 class="mb-4 text-xl font-semibold">{AppRoute::NewExpenseCategory.label()}</h1>
        <CategoryForm model />
    }
}
