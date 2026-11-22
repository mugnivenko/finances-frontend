use leptos::prelude::*;

use domain::accounts::{AccountRepository, KindInfo};
use domain::shared::currency::{CurrencyInfo, CurrencyRepository};

use crate::shared::api::{AccountRepositoryImpl, ApiClient, CurrencyData, CurrencyRepositoryImpl, KindData};

#[must_use]
pub fn load_currencies() -> Resource<Vec<CurrencyData>> {
    Resource::new(|| (), |()| fetch_currencies())
}

#[must_use]
pub fn load_kinds() -> Resource<Vec<KindData>> {
    Resource::new(|| (), |()| fetch_kinds())
}

pub async fn domain_currencies(currencies: Resource<Vec<CurrencyData>>) -> Vec<CurrencyInfo> {
    currencies.await.into_iter().map(CurrencyInfo::from).collect()
}

pub async fn domain_kinds(kinds: Resource<Vec<KindData>>) -> Vec<KindInfo> {
    kinds.await.into_iter().map(KindInfo::from).collect()
}

async fn fetch_currencies() -> Vec<CurrencyData> {
    let repository = CurrencyRepositoryImpl::new(ApiClient::default());
    let currencies = repository.list().await.unwrap_or_default();
    currencies.into_iter().map(CurrencyData::from).collect()
}

async fn fetch_kinds() -> Vec<KindData> {
    let repository = AccountRepositoryImpl::new(ApiClient::default());
    let kinds = repository.kinds().await.unwrap_or_default();
    kinds.into_iter().map(KindData::from).collect()
}
