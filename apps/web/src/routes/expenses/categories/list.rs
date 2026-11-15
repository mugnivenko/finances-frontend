use leptos::prelude::*;
use leptos_router::components::Route;
use leptos_router::{Lazy, LazyRoute, lazy_route};

use crate::pages::expenses::categories::list::CategoriesPage;
use crate::shared::model::AppRoute;

struct CategoriesView;

#[lazy_route]
impl LazyRoute for CategoriesView {
    fn data() -> Self {
        Self
    }

    fn view(this: Self) -> AnyView {
        let CategoriesView = this;

        view! { <CategoriesPage /> }.into_any()
    }
}

#[component(transparent)]
pub fn CategoriesRoute() -> impl leptos_router::MatchNestedRoutes + Clone {
    view! { <Route path=AppRoute::ExpenseCategories view={Lazy::<CategoriesView>::new()} /> }.into_inner()
}
