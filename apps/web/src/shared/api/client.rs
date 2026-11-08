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
