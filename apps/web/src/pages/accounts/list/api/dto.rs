use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use domain::accounts::AccountSummary;

use crate::shared::api::{CurrencyData, KindData};

#[derive(Clone, Serialize, Deserialize)]
pub struct AccountSummaryData {
    id: String,
    name: String,
    kind: KindData,
    currency: CurrencyData,
    created_at: Timestamp,
}

impl From<AccountSummary> for AccountSummaryData {
    fn from(account: AccountSummary) -> Self {
        Self {
            id: account.id().to_owned(),
            name: account.name().to_owned(),
            kind: account.kind().clone().into(),
            currency: account.currency().clone().into(),
            created_at: account.created_at(),
        }
    }
}

impl From<AccountSummaryData> for AccountSummary {
    fn from(data: AccountSummaryData) -> Self {
        Self::new(data.id, data.name, data.kind.into(), data.currency.into(), data.created_at)
    }
}
