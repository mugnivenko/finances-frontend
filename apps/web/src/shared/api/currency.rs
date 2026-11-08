use contracts::currencies::CurrencyOutput;
use orpc_client::ClientError;

use domain::RepositoryError;
use domain::shared::currency::{CurrencyInfo, CurrencyRepository};

use crate::shared::api::ApiClient;

const LIST: &str = "currencies.list";

#[derive(Clone)]
pub struct CurrencyRepositoryImpl {
    client: ApiClient,
}

impl CurrencyRepositoryImpl {
    #[must_use]
    pub fn new(client: ApiClient) -> Self {
        Self { client }
    }
}

impl CurrencyRepository for CurrencyRepositoryImpl {
    async fn list(&self) -> Result<Vec<CurrencyInfo>, RepositoryError> {
        self.client
            .call::<_, Vec<CurrencyOutput>>(LIST, &())
            .await
            .map(|currencies| {
                currencies
                    .into_iter()
                    .map(|currency| CurrencyInfo::new(currency.code, currency.label))
                    .collect()
            })
            .map_err(list_error)
    }
}

fn list_error(error: ClientError) -> RepositoryError {
    tracing::error!(?error, "currencies.list failed");
    match error {
        ClientError::Rpc(error) if error.status < 500 => RepositoryError::Rejected(error.message),
        _ => RepositoryError::Unavailable,
    }
}
