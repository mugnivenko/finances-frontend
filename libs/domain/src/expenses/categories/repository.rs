use std::future::Future;

use super::{CreateExpenseCategoryError, ExpenseCategory, NewExpenseCategory};

pub trait ExpenseCategoryRepository {
    fn create(&self, category: NewExpenseCategory) -> impl Future<Output = Result<ExpenseCategory, CreateExpenseCategoryError>>;
}
