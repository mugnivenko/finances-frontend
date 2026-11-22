mod dto;

use leptos::prelude::*;

use domain::RepositoryError;
use domain::accounts::{AccountRepository, AccountSummary};

use crate::shared::api::{AccountRepositoryImpl, ApiClient, RepositoryErrorData};
use dto::AccountSummaryData;

pub type AccountsResult = Result<Vec<AccountSummaryData>, RepositoryErrorData>;

#[must_use]
pub fn load_accounts() -> Resource<AccountsResult> {
    Resource::new(|| (), |()| fetch_accounts())
}

async fn fetch_accounts() -> AccountsResult {
    let repository = AccountRepositoryImpl::new(ApiClient::default());
    let accounts = repository.list().await.map_err(RepositoryErrorData::from)?;
    Ok(accounts.into_iter().map(AccountSummaryData::from).collect())
}

#[must_use]
pub fn accounts_signal(accounts: Resource<AccountsResult>) -> Signal<Option<Result<Vec<AccountSummary>, RepositoryError>>> {
    Memo::new(move |_| accounts.get().map(into_domain)).into()
}

fn into_domain(result: AccountsResult) -> Result<Vec<AccountSummary>, RepositoryError> {
    let accounts = result.map_err(RepositoryError::from)?;
    Ok(accounts.into_iter().map(AccountSummary::from).collect())
}
