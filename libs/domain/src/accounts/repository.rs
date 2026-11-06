use std::future::Future;

use super::{Account, NewAccount};
use crate::RepositoryError;

pub trait AccountRepository {
    fn create(&self, account: NewAccount) -> impl Future<Output = Result<Account, RepositoryError>>;
}
