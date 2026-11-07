use orpc_client::ClientError;

use serde::{Deserialize, Serialize};

use domain::RepositoryError;
use domain::accounts::{Account, AccountRepository, NewAccount};

use super::ApiClient;

const CREATE: &str = "accounts.create";

#[derive(Serialize)]
struct CreateAccountInput {
    name: String,
    kind: String,
    currency: String,
}

impl From<NewAccount> for CreateAccountInput {
    fn from(account: NewAccount) -> Self {
        Self {
            name: account.name,
            kind: account.kind,
            currency: account.currency,
        }
    }
}

#[derive(Deserialize)]
struct AccountOutput {
    id: String,
    name: String,
    kind: String,
    currency: String,
}

impl From<AccountOutput> for Account {
    fn from(output: AccountOutput) -> Self {
        Self {
            id: output.id,
            name: output.name,
            kind: output.kind,
            currency: output.currency,
        }
    }
}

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
    async fn create(&self, account: NewAccount) -> Result<Account, RepositoryError> {
        self.client
            .call::<_, AccountOutput>(CREATE, &CreateAccountInput::from(account))
            .await
            .map(Account::from)
            .map_err(repository_error)
    }
}

fn repository_error(error: ClientError) -> RepositoryError {
    match error {
        ClientError::Rpc(error) => RepositoryError::Rejected(error.message),
        _ => RepositoryError::Unavailable,
    }
}
