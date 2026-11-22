use leptos::prelude::*;
use leptos_router::components::Route;
use leptos_router::{Lazy, LazyRoute, lazy_route};

use crate::app::providers::AppServices;
use crate::pages::expenses::categories::new::{CreateCategoryViewModelDeps, CreateCategoryViewModel, NewCategoryPage};
use crate::shared::api::{ApiClient, ExpenseCategoryRepositoryImpl};
use crate::shared::model::{AppRoute, RouterNavigator};

struct NewCategoryView;

#[lazy_route]
impl LazyRoute for NewCategoryView {
    fn data() -> Self {
        Self
    }

    fn view(this: Self) -> AnyView {
        let NewCategoryView = this;
        let AppServices { notifier, breadcrumbs } = expect_context::<AppServices>();

        let model = CreateCategoryViewModel::new(CreateCategoryViewModelDeps {
            repository: ExpenseCategoryRepositoryImpl::new(ApiClient::default()),
            notifier,
            navigator: RouterNavigator::new(),
            breadcrumbs,
        });

        view! { <NewCategoryPage model /> }.into_any()
    }
}

#[component(transparent)]
pub fn NewCategoryRoute() -> impl leptos_router::MatchNestedRoutes + Clone {
    view! { <Route path=AppRoute::NewExpenseCategory view={Lazy::<NewCategoryView>::new()} /> }.into_inner()
}
