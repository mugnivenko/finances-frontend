use jiff::Timestamp;

use super::KindInfo;
use crate::shared::currency::CurrencyInfo;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountSummary {
    id: String,
    name: String,
    kind: KindInfo,
    currency: CurrencyInfo,
    created_at: Timestamp,
}

impl AccountSummary {
    #[must_use]
    pub fn new(id: impl Into<String>, name: impl Into<String>, kind: KindInfo, currency: CurrencyInfo, created_at: Timestamp) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind,
            currency,
            created_at,
        }
    }

    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn kind(&self) -> &KindInfo {
        &self.kind
    }

    #[must_use]
    pub fn currency(&self) -> &CurrencyInfo {
        &self.currency
    }

    #[must_use]
    pub fn created_at(&self) -> Timestamp {
        self.created_at
    }
}
