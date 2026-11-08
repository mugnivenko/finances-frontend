#![expect(clippy::must_use_candidate, reason = "Leptos #[component] drops #[must_use]")]

mod list;
mod new;

use leptos::prelude::*;
use leptos_router::any_nested_route::IntoAnyNestedRoute;

use list::AccountsRoute;
use new::NewAccountRoute;

#[component(transparent)]
pub fn AccountsRoutes() -> impl leptos_router::MatchNestedRoutes + Clone {
    view! {
        <AccountsRoute />
        <NewAccountRoute />
    }
    .into_inner()
    .into_any_nested_route()
}
