use std::sync::Arc;

use orpc_client::{Client, ClientError};

use serde::Serialize;
use serde::de::DeserializeOwned;

const API_URL: &str = env!("API_URL");

#[derive(Clone)]
pub struct ApiClient {
    client: Arc<Client>,
}

impl ApiClient {
    #[must_use]
    pub fn new(base_url: &str) -> Self {
        Self {
            client: Arc::new(Client::new(base_url)),
        }
    }

    pub(crate) async fn call<Input: Serialize, Output: DeserializeOwned>(&self, path: &str, input: &Input) -> Result<Output, ClientError> {
        self.client.call(path, input).await
    }
}

impl Default for ApiClient {
    fn default() -> Self {
        Self::new(API_URL)
    }
}
