use leptos::prelude::*;
use leptos_router::components::Route;
use leptos_router::{Lazy, LazyRoute, lazy_route};

use crate::app::providers::AppServices;
use crate::pages::expenses::categories::list::{
    CategoriesPage, CategoriesResult, CategoriesViewModel, CategoriesViewModelDeps, categories_signal, load_categories,
};
use crate::shared::model::AppRoute;

struct CategoriesView {
    categories_resource: Resource<CategoriesResult>,
}

#[lazy_route]
impl LazyRoute for CategoriesView {
    fn data() -> Self {
        Self {
            categories_resource: load_categories(),
        }
    }

    fn view(this: Self) -> AnyView {
        let CategoriesView { categories_resource } = this;
        let refetch = Callback::new(move |()| categories_resource.refetch());
        let AppServices { breadcrumbs, .. } = expect_context::<AppServices>();

        view! {
            <Suspense>
                {move || Suspend::new(async move {
                    let _ = categories_resource.await;
                    let categories = categories_signal(categories_resource);
                    let model = CategoriesViewModel::new(CategoriesViewModelDeps {
                        categories,
                        refetch,
                        breadcrumbs,
                    });
                    view! { <CategoriesPage model /> }
                })}
            </Suspense>
        }
        .into_any()
    }
}

#[component(transparent)]
pub fn CategoriesRoute() -> impl leptos_router::MatchNestedRoutes + Clone {
    view! { <Route path=AppRoute::ExpenseCategories view={Lazy::<CategoriesView>::new()} /> }.into_inner()
}
