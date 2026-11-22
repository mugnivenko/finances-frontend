use leptos::prelude::*;
use leptos_router::components::Route;
use leptos_router::{Lazy, LazyRoute, lazy_route};

use crate::app::providers::AppServices;
use crate::pages::accounts::new::{
    CreateAccountViewModel, CreateAccountViewModelDeps, NewAccountPage, domain_currencies, domain_kinds, load_currencies, load_kinds,
};
use crate::shared::api::{AccountRepositoryImpl, ApiClient, CurrencyData, KindData};
use crate::shared::model::AppRoute;

struct NewAccountView {
    currencies: Resource<Vec<CurrencyData>>,
    kinds: Resource<Vec<KindData>>,
}

#[lazy_route]
impl LazyRoute for NewAccountView {
    fn data() -> Self {
        Self {
            currencies: load_currencies(),
            kinds: load_kinds(),
        }
    }

    fn view(this: Self) -> AnyView {
        let NewAccountView { currencies, kinds } = this;
        let AppServices { notifier, breadcrumbs } = expect_context::<AppServices>();

        view! {
            <Suspense>
                {move || Suspend::new(async move {
                    let model = CreateAccountViewModel::new(CreateAccountViewModelDeps {
                        repository: AccountRepositoryImpl::new(ApiClient::default()),
                        currencies: domain_currencies(currencies).await,
                        kinds: domain_kinds(kinds).await,
                        notifier,
                        breadcrumbs,
                    });
                    view! { <NewAccountPage model /> }
                })}
            </Suspense>
        }
        .into_any()
    }
}

#[component(transparent)]
pub fn NewAccountRoute() -> impl leptos_router::MatchNestedRoutes + Clone {
    view! { <Route path=AppRoute::NewAccount view={Lazy::<NewAccountView>::new()} /> }.into_inner()
}
