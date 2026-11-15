use std::error::Error;
use std::sync::Arc;

use orpc_client::{Client, ClientError};

use serde::Serialize;
use serde::de::DeserializeOwned;

use domain::RepositoryError;

const API_URL: &str = env!("API_URL");

pub(crate) fn repository_error(path: &str, error: ClientError) -> RepositoryError {
    match error {
        ClientError::Transport(_) => {
            tracing::warn!(?error, "{path} unreachable");
            RepositoryError::Unavailable
        }
        ClientError::Rpc(ref rpc) if matches!(rpc.status, 502..=504) => {
            tracing::warn!(?error, "{path} unavailable");
            RepositoryError::Unavailable
        }
        error => {
            tracing::error!(?error, "{path} failed");
            storage_error(error.to_string())
        }
    }
}

pub(crate) fn storage_error(message: String) -> RepositoryError {
    RepositoryError::Storage(Arc::from(Box::<dyn Error + Send + Sync>::from(message)))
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
