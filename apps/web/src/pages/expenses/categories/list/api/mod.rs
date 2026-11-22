mod dto;

use leptos::prelude::*;

use domain::RepositoryError;
use domain::expenses::categories::{ExpenseCategory, ExpenseCategoryRepository};

use crate::shared::api::{ApiClient, ExpenseCategoryRepositoryImpl, RepositoryErrorData};
use dto::ExpenseCategoryData;

pub type CategoriesResult = Result<Vec<ExpenseCategoryData>, RepositoryErrorData>;

#[must_use]
pub fn load_categories() -> Resource<CategoriesResult> {
    Resource::new(|| (), |()| fetch_categories())
}

async fn fetch_categories() -> CategoriesResult {
    let repository = ExpenseCategoryRepositoryImpl::new(ApiClient::default());
    let categories = repository.list().await.map_err(RepositoryErrorData::from)?;
    Ok(categories.into_iter().map(ExpenseCategoryData::from).collect())
}

#[must_use]
pub fn categories_signal(categories: Resource<CategoriesResult>) -> Signal<Option<Result<Vec<ExpenseCategory>, RepositoryError>>> {
    Memo::new(move |_| categories.get().map(into_domain)).into()
}

fn into_domain(result: CategoriesResult) -> Result<Vec<ExpenseCategory>, RepositoryError> {
    let categories = result.map_err(RepositoryError::from)?;
    Ok(categories.into_iter().map(ExpenseCategory::from).collect())
}
