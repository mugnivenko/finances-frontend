use std::sync::Arc;

use orpc_client::{Client, ClientError};

use serde::Serialize;
use serde::de::DeserializeOwned;

use domain::RepositoryError;

const API_URL: &str = env!("API_URL");

pub(crate) fn repository_error(path: &str, error: ClientError) -> RepositoryError {
    tracing::error!(?error, "{path} failed");
    match error {
        ClientError::Rpc(error) if error.status < 500 => RepositoryError::Rejected(error.message),
        _ => RepositoryError::Unavailable,
    }
}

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
        let call = self.client.call(path, input);
        #[cfg(target_arch = "wasm32")]
        let call = send_wrapper::SendWrapper::new(call);
        call.await
    }
}

impl Default for ApiClient {
    fn default() -> Self {
        Self::new(&base_url())
    }
}

#[cfg(feature = "ssr")]
fn base_url() -> String {
    std::env::var("SSR_API_URL").unwrap_or_else(|_| API_URL.to_owned())
}

#[cfg(not(feature = "ssr"))]
fn base_url() -> String {
    API_URL.to_owned()
}
