use leptos::prelude::*;
use leptos_router::components::Route;
use leptos_router::{Lazy, LazyRoute, lazy_route};

use domain::RepositoryError;
use domain::expenses::categories::{ExpenseCategory, ExpenseCategoryRepository};

use crate::pages::expenses::categories::list::{CategoriesPage, CategoriesViewModel};
use crate::shared::api::{ApiClient, ExpenseCategoryData, ExpenseCategoryRepositoryImpl, RepositoryErrorData};
use crate::shared::model::AppRoute;

type CategoriesResult = Result<Vec<ExpenseCategoryData>, RepositoryErrorData>;

struct CategoriesView {
    categories: Resource<CategoriesResult>,
}

#[lazy_route]
impl LazyRoute for CategoriesView {
    fn data() -> Self {
        let repository = ExpenseCategoryRepositoryImpl::new(ApiClient::default());

        Self {
            categories: Resource::new(
                || (),
                move |()| {
                    let repository = repository.clone();
                    async move {
                        repository
                            .list()
                            .await
                            .map(|categories| categories.into_iter().map(ExpenseCategoryData::from).collect())
                            .map_err(RepositoryErrorData::from)
                    }
                },
            ),
        }
    }

    fn view(this: Self) -> AnyView {
        let CategoriesView { categories } = this;
        let refetch = Callback::new(move |()| categories.refetch());

        view! {
            <Suspense>
                {move || Suspend::new(async move {
                    let _ = categories.await;
                    let domain_categories = Signal::derive(move || {
                        categories.get().map(|result| {
                            result
                                .map(|categories| categories.into_iter().map(ExpenseCategory::from).collect())
                                .map_err(RepositoryError::from)
                        })
                    });
                    view! { <CategoriesPage model=CategoriesViewModel::new(domain_categories, refetch) /> }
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
