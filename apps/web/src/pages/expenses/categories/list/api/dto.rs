use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use domain::expenses::categories::{ExpenseCategory, ExpenseCategoryDescription, ExpenseCategoryId, ExpenseCategoryName};

#[derive(Clone, Serialize, Deserialize)]
pub struct ExpenseCategoryData {
    id: Uuid,
    name: String,
    description: String,
    created_at: Timestamp,
    modified_at: Timestamp,
}

impl From<ExpenseCategory> for ExpenseCategoryData {
    fn from(category: ExpenseCategory) -> Self {
        Self {
            id: category.id().into(),
            name: category.name().as_str().to_owned(),
            description: category.description().as_str().to_owned(),
            created_at: category.created_at(),
            modified_at: category.modified_at(),
        }
    }
}

impl From<ExpenseCategoryData> for ExpenseCategory {
    fn from(data: ExpenseCategoryData) -> Self {
        Self::reconstitute(
            ExpenseCategoryId::from(data.id),
            ExpenseCategoryName::reconstitute(data.name),
            ExpenseCategoryDescription::reconstitute(data.description),
            data.created_at,
            data.modified_at,
        )
    }
}
