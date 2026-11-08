use leptos::prelude::*;
use leptos_router::components::Route;
use leptos_router::{Lazy, LazyRoute, lazy_route};
use serde::{Deserialize, Serialize};

use domain::accounts::{AccountRepository, KindInfo};
use domain::shared::currency::{CurrencyInfo, CurrencyRepository};

use crate::pages::accounts::new::{CreateAccountViewModel, NewAccountPage};
use crate::shared::api::{AccountRepositoryImpl, ApiClient, CurrencyRepositoryImpl};
use crate::shared::model::AppRoute;
use crate::shared::ui::SonnerViewModel;

#[derive(Clone, Serialize, Deserialize)]
struct KindData {
    code: String,
    label: String,
}

impl From<KindInfo> for KindData {
    fn from(kind: KindInfo) -> Self {
        Self {
            code: kind.code().to_owned(),
            label: kind.label().to_owned(),
        }
    }
}

impl From<KindData> for KindInfo {
    fn from(data: KindData) -> Self {
        Self::new(data.code, data.label)
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct CurrencyData {
    code: String,
    label: String,
}

impl From<CurrencyInfo> for CurrencyData {
    fn from(currency: CurrencyInfo) -> Self {
        Self {
            code: currency.code().to_owned(),
            label: currency.label().to_owned(),
        }
    }
}

impl From<CurrencyData> for CurrencyInfo {
    fn from(data: CurrencyData) -> Self {
        Self::new(data.code, data.label)
    }
}

struct NewAccountView {
    currencies: Resource<Vec<CurrencyData>>,
    kinds: Resource<Vec<KindData>>,
}

#[lazy_route]
impl LazyRoute for NewAccountView {
    fn data() -> Self {
        let currency_repo = CurrencyRepositoryImpl::new(ApiClient::default());
        let account_repo = AccountRepositoryImpl::new(ApiClient::default());

        Self {
            currencies: Resource::new(
                || (),
                move |()| {
                    let currency_repo = currency_repo.clone();
                    async move {
                        currency_repo
                            .list()
                            .await
                            .map(|currencies| currencies.into_iter().map(CurrencyData::from).collect())
                            .unwrap_or_default()
                    }
                },
            ),
            kinds: Resource::new(
                || (),
                move |()| {
                    let account_repo = account_repo.clone();
                    async move {
                        account_repo
                            .kinds()
                            .await
                            .map(|kinds| kinds.into_iter().map(KindData::from).collect())
                            .unwrap_or_default()
                    }
                },
            ),
        }
    }

    fn view(this: Self) -> AnyView {
        let NewAccountView { currencies, kinds } = this;
        let notifier = expect_context::<SonnerViewModel>();

        view! {
            <Suspense>
                {move || Suspend::new(async move {
                    let model = CreateAccountViewModel::new(
                        AccountRepositoryImpl::new(ApiClient::default()),
                        currencies.await.into_iter().map(CurrencyInfo::from).collect(),
                        kinds.await.into_iter().map(KindInfo::from).collect(),
                        notifier,
                    );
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
