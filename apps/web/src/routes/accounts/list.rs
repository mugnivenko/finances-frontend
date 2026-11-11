use leptos::prelude::*;
use leptos_router::components::Route;
use leptos_router::{Lazy, LazyRoute, lazy_route};

use domain::RepositoryError;
use domain::accounts::{AccountRepository, AccountSummary};

use crate::pages::accounts::list::{AccountsPage, AccountsViewModel};
use crate::shared::api::{AccountRepositoryImpl, AccountSummaryData, ApiClient, RepositoryErrorData};
use crate::shared::model::AppRoute;

type AccountsResult = Result<Vec<AccountSummaryData>, RepositoryErrorData>;

struct AccountsView {
    accounts: Resource<AccountsResult>,
}

#[lazy_route]
impl LazyRoute for AccountsView {
    fn data() -> Self {
        let account_repo = AccountRepositoryImpl::new(ApiClient::default());

        Self {
            accounts: Resource::new(
                || (),
                move |()| {
                    let account_repo = account_repo.clone();
                    async move {
                        account_repo
                            .list()
                            .await
                            .map(|accounts| accounts.into_iter().map(AccountSummaryData::from).collect())
                            .map_err(RepositoryErrorData::from)
                    }
                },
            ),
        }
    }

    fn view(this: Self) -> AnyView {
        let AccountsView { accounts } = this;
        let domain_accounts = Memo::new(move |_| {
            accounts.get().map(|result| {
                result
                    .map(|accounts| accounts.into_iter().map(AccountSummary::from).collect())
                    .map_err(RepositoryError::from)
            })
        });
        let refetch = Callback::new(move |()| accounts.refetch());

        view! {
            <Suspense>
                {move || Suspend::new(async move {
                    let _ = accounts.await;
                    view! { <AccountsPage model=AccountsViewModel::new(domain_accounts.into(), refetch) /> }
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
