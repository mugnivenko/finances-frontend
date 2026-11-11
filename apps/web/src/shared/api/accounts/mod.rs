use contracts::accounts::{AccountKindOutput, AccountOutput, AccountSummaryOutput, CreateAccountFailure, CreateAccountInput};
use orpc_client::ClientError;

use domain::RepositoryError;
use domain::accounts::{Account, AccountRepository, AccountSummary, CreateAccountError, KindInfo, NewAccount};
use domain::shared::currency::CurrencyInfo;

use super::ApiClient;
use super::client::repository_error;

mod dto;

pub use dto::{AccountSummaryData, CurrencyData, KindData, RepositoryErrorData};

const CREATE: &str = "accounts.create";
const KINDS: &str = "accounts.kinds";
const LIST: &str = "accounts.list";

#[derive(Clone)]
pub struct AccountRepositoryImpl {
    client: ApiClient,
}

impl AccountRepositoryImpl {
    #[must_use]
    pub fn new(client: ApiClient) -> Self {
        Self { client }
    }
}

impl AccountRepository for AccountRepositoryImpl {
    async fn create(&self, account: NewAccount) -> Result<Account, CreateAccountError> {
        self.client
            .call::<_, AccountOutput>(CREATE, &create_input(account))
            .await
            .map(account_from)
            .map_err(create_error)
    }

    async fn kinds(&self) -> Result<Vec<KindInfo>, RepositoryError> {
        self.client
            .call::<_, Vec<AccountKindOutput>>(KINDS, &())
            .await
            .map(|kinds| kinds.into_iter().map(|kind| KindInfo::new(kind.code, kind.label)).collect())
            .map_err(|error| repository_error(KINDS, error))
    }

    async fn list(&self) -> Result<Vec<AccountSummary>, RepositoryError> {
        self.client
            .call::<_, Vec<AccountSummaryOutput>>(LIST, &())
            .await
            .map(|accounts| accounts.into_iter().map(summary_from).collect())
            .map_err(|error| repository_error(LIST, error))
    }
}

fn summary_from(output: AccountSummaryOutput) -> AccountSummary {
    AccountSummary::new(
        output.id.to_string(),
        output.name,
        KindInfo::new(output.kind.code, output.kind.label),
        CurrencyInfo::new(output.currency.code, output.currency.label),
        output.created_at,
    )
}

fn create_input(account: NewAccount) -> CreateAccountInput {
    CreateAccountInput {
        name: account.name,
        kind: account.kind,
        currency: account.currency,
    }
}

fn account_from(output: AccountOutput) -> Account {
    Account {
        id: output.id.to_string(),
        name: output.name,
        kind: output.kind,
        currency: output.currency,
    }
}

fn create_error(error: ClientError) -> CreateAccountError {
    let ClientError::Rpc(error) = error else {
        return CreateAccountError::Unavailable;
    };

    match CreateAccountFailure::from_error(&error) {
        Some(CreateAccountFailure::EmptyName) => CreateAccountError::EmptyName,
        Some(CreateAccountFailure::UnknownKind) => CreateAccountError::UnknownKind,
        Some(CreateAccountFailure::UnsupportedCurrency) => CreateAccountError::UnsupportedCurrency,
        Some(CreateAccountFailure::AlreadyExists) => CreateAccountError::AlreadyExists,
        None if error.status >= 500 => CreateAccountError::Unavailable,
        None => CreateAccountError::Rejected(error.message),
    }
}
