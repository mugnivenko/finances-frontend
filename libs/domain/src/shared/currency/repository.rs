use std::future::Future;

use super::CurrencyInfo;
use crate::RepositoryError;

pub trait CurrencyRepository {
    fn list(&self) -> impl Future<Output = Result<Vec<CurrencyInfo>, RepositoryError>>;
}
