use serde::{Deserialize, Serialize};

use domain::RepositoryError;
use domain::accounts::KindInfo;
use domain::shared::currency::CurrencyInfo;

use crate::shared::api::client::storage_error;

#[derive(Clone, Serialize, Deserialize)]
pub struct KindData {
    code: String,
    label: String,
}

impl From<KindInfo> for KindData {
    fn from(kind: KindInfo) -> Self {
        Self {
            code: kind.code().to_owned(),
            label: kind.label().to_owned(),
        }
    }
}

impl From<KindData> for KindInfo {
    fn from(data: KindData) -> Self {
        Self::new(data.code, data.label)
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct CurrencyData {
    code: String,
    label: String,
}

impl From<CurrencyInfo> for CurrencyData {
    fn from(currency: CurrencyInfo) -> Self {
        Self {
            code: currency.code().to_owned(),
            label: currency.label().to_owned(),
        }
    }
}

impl From<CurrencyData> for CurrencyInfo {
    fn from(data: CurrencyData) -> Self {
        Self::new(data.code, data.label)
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub enum RepositoryErrorData {
    Unavailable,
    Storage(String),
}

impl From<RepositoryError> for RepositoryErrorData {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::Unavailable => Self::Unavailable,
            RepositoryError::Storage(cause) => Self::Storage(cause.to_string()),
        }
    }
}

impl From<RepositoryErrorData> for RepositoryError {
    fn from(data: RepositoryErrorData) -> Self {
        match data {
            RepositoryErrorData::Unavailable => Self::Unavailable,
            RepositoryErrorData::Storage(message) => storage_error(message),
        }
    }
}
