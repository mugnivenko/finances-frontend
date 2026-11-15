#![expect(clippy::must_use_candidate, reason = "Leptos #[component] drops #[must_use]")]

mod categories;

use leptos::prelude::*;
use leptos_router::any_nested_route::IntoAnyNestedRoute;

use categories::{CategoriesRoute, NewCategoryRoute};

#[component(transparent)]
pub fn ExpensesRoutes() -> impl leptos_router::MatchNestedRoutes + Clone {
    view! {
        <CategoriesRoute />
        <NewCategoryRoute />
    }
    .into_inner()
    .into_any_nested_route()
}
