use leptos::prelude::*;
use leptos_router::components::Route;
use leptos_router::{Lazy, LazyRoute, lazy_route};

use crate::app::providers::AppServices;
use crate::pages::home::{HomePage, HomeViewModel};
use crate::shared::model::AppRoute;

struct HomeView;

#[lazy_route]
impl LazyRoute for HomeView {
    fn data() -> Self {
        Self
    }

    fn view(this: Self) -> AnyView {
        let HomeView = this;
        let AppServices { breadcrumbs, .. } = expect_context::<AppServices>();

        let model = HomeViewModel::new(breadcrumbs);

        view! { <HomePage model /> }.into_any()
    }
}

#[component(transparent)]
pub fn HomeRoute() -> impl leptos_router::MatchNestedRoutes + Clone {
    view! { <Route path=AppRoute::Home view={Lazy::<HomeView>::new()} /> }.into_inner()
}
