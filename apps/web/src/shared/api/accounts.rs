use contracts::accounts::{AccountKindOutput, AccountOutput, CreateAccountFailure, CreateAccountInput};
use orpc_client::ClientError;

use domain::RepositoryError;
use domain::accounts::{Account, AccountRepository, CreateAccountError, KindInfo, NewAccount};

use super::ApiClient;

const CREATE: &str = "accounts.create";
const KINDS: &str = "accounts.kinds";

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
            .map_err(kinds_error)
    }
}

fn kinds_error(error: ClientError) -> RepositoryError {
    tracing::error!(?error, "accounts.kinds failed");
    match error {
        ClientError::Rpc(error) if error.status < 500 => RepositoryError::Rejected(error.message),
        _ => RepositoryError::Unavailable,
    }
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
