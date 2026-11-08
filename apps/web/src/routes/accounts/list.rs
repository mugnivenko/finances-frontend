use leptos::prelude::*;
use leptos_router::components::Route;
use leptos_router::{Lazy, LazyRoute, lazy_route};

use crate::pages::accounts::list::AccountsPage;
use crate::shared::model::AppRoute;

struct AccountsView;

#[lazy_route]
impl LazyRoute for AccountsView {
    fn data() -> Self {
        Self
    }

    fn view(this: Self) -> AnyView {
        let AccountsView = this;
        view! { <AccountsPage /> }.into_any()
    }
}

#[component(transparent)]
pub fn AccountsRoute() -> impl leptos_router::MatchNestedRoutes + Clone {
    view! { <Route path=AppRoute::Accounts view={Lazy::<AccountsView>::new()} /> }.into_inner()
}
