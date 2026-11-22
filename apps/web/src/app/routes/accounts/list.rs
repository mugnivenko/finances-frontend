use leptos::prelude::*;
use leptos_router::components::Route;
use leptos_router::{Lazy, LazyRoute, lazy_route};

use crate::app::providers::AppServices;
use crate::pages::accounts::list::{AccountsViewModelDeps, AccountsPage, AccountsResult, AccountsViewModel, accounts_signal, load_accounts};
use crate::shared::model::AppRoute;

struct AccountsView {
    accounts_resource: Resource<AccountsResult>,
}

#[lazy_route]
impl LazyRoute for AccountsView {
    fn data() -> Self {
        Self {
            accounts_resource: load_accounts(),
        }
    }

    fn view(this: Self) -> AnyView {
        let AccountsView { accounts_resource } = this;
        let refetch = Callback::new(move |()| accounts_resource.refetch());
        let AppServices { breadcrumbs, .. } = expect_context::<AppServices>();

        view! {
            <Suspense>
                {move || Suspend::new(async move {
                    let _ = accounts_resource.await;
                    let accounts = accounts_signal(accounts_resource);
                    let model = AccountsViewModel::new(AccountsViewModelDeps {
                        accounts,
                        refetch,
                        breadcrumbs,
                    });
                    view! { <AccountsPage model /> }
                })}
            </Suspense>
        }
        .into_any()
    }
}

#[component(transparent)]
pub fn AccountsRoute() -> impl leptos_router::MatchNestedRoutes + Clone {
    view! { <Route path=AppRoute::Accounts view={Lazy::<AccountsView>::new()} /> }.into_inner()
}
