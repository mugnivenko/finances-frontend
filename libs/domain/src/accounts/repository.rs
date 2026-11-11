use std::future::Future;

use super::{Account, AccountSummary, CreateAccountError, KindInfo, NewAccount};
use crate::RepositoryError;

pub trait AccountRepository {
    fn create(&self, account: NewAccount) -> impl Future<Output = Result<Account, CreateAccountError>>;

    fn kinds(&self) -> impl Future<Output = Result<Vec<KindInfo>, RepositoryError>>;

    fn list(&self) -> impl Future<Output = Result<Vec<AccountSummary>, RepositoryError>>;
}
