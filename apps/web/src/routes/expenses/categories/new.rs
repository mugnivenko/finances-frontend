use leptos::prelude::*;
use leptos_router::components::Route;
use leptos_router::{Lazy, LazyRoute, lazy_route};

use crate::pages::expenses::categories::new::{CreateCategoryViewModel, NewCategoryPage};
use crate::shared::api::{ApiClient, ExpenseCategoryRepositoryImpl};
use crate::shared::model::{AppRoute, RouterNavigator};
use crate::shared::ui::SonnerViewModel;

struct NewCategoryView;

#[lazy_route]
impl LazyRoute for NewCategoryView {
    fn data() -> Self {
        Self
    }

    fn view(this: Self) -> AnyView {
        let NewCategoryView = this;

        let model = CreateCategoryViewModel::new(
            ExpenseCategoryRepositoryImpl::new(ApiClient::default()),
            expect_context::<SonnerViewModel>(),
            RouterNavigator::new(),
        );

        view! { <NewCategoryPage model /> }.into_any()
    }
}

#[component(transparent)]
pub fn NewCategoryRoute() -> impl leptos_router::MatchNestedRoutes + Clone {
    view! { <Route path=AppRoute::NewExpenseCategory view={Lazy::<NewCategoryView>::new()} /> }.into_inner()
}
