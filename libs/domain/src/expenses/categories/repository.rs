use std::future::Future;

use super::{CreateExpenseCategoryError, ExpenseCategory, NewExpenseCategory};
use crate::RepositoryError;

pub trait ExpenseCategoryRepository {
    fn create(&self, category: NewExpenseCategory) -> impl Future<Output = Result<ExpenseCategory, CreateExpenseCategoryError>>;

    fn list(&self) -> impl Future<Output = Result<Vec<ExpenseCategory>, RepositoryError>>;
}
