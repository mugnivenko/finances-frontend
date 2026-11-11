use contracts::currencies::CurrencyOutput;

use domain::RepositoryError;
use domain::shared::currency::{CurrencyInfo, CurrencyRepository};

use crate::shared::api::ApiClient;
use crate::shared::api::client::repository_error;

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
            .map_err(|error| repository_error(LIST, error))
    }
}
