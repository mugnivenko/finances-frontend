use std::future::Future;

use super::{Account, CreateAccountError, NewAccount};

pub trait AccountRepository {
    fn create(&self, account: NewAccount) -> impl Future<Output = Result<Account, CreateAccountError>>;
}
