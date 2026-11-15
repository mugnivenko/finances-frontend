use contracts::expenses::{
    CreateExpenseCategoryFailure, CreateExpenseCategoryInput, ExpenseCategoryDescriptionFailure, ExpenseCategoryNameFailure,
    ExpenseCategoryOutput,
};
use orpc_client::ClientError;

use domain::RepositoryError;
use domain::expenses::categories::{
    CreateExpenseCategoryError, ExpenseCategory, ExpenseCategoryDescription, ExpenseCategoryDescriptionError, ExpenseCategoryId,
    ExpenseCategoryName, ExpenseCategoryNameError, ExpenseCategoryRepository, NewExpenseCategory,
};

use crate::shared::api::ApiClient;
use crate::shared::api::client::repository_error;

mod dto;

pub use dto::ExpenseCategoryData;

const CREATE: &str = "expenses.categories.create";
const LIST: &str = "expenses.categories.list";

#[derive(Clone)]
pub struct ExpenseCategoryRepositoryImpl {
    client: ApiClient,
}

impl ExpenseCategoryRepositoryImpl {
    #[must_use]
    pub fn new(client: ApiClient) -> Self {
        Self { client }
    }
}

impl ExpenseCategoryRepository for ExpenseCategoryRepositoryImpl {
    async fn create(&self, category: NewExpenseCategory) -> Result<ExpenseCategory, CreateExpenseCategoryError> {
        self.client
            .call::<_, ExpenseCategoryOutput>(CREATE, &create_input(category))
            .await
            .map(category_from)
            .map_err(create_error)
    }

    async fn list(&self) -> Result<Vec<ExpenseCategory>, RepositoryError> {
        self.client
            .call::<_, Vec<ExpenseCategoryOutput>>(LIST, &())
            .await
            .map(|categories| categories.into_iter().map(category_from).collect())
            .map_err(|error| repository_error(LIST, error))
    }
}

fn create_input(category: NewExpenseCategory) -> CreateExpenseCategoryInput {
    CreateExpenseCategoryInput {
        name: category.name.into(),
        description: category.description.into(),
    }
}

fn category_from(output: ExpenseCategoryOutput) -> ExpenseCategory {
    ExpenseCategory::reconstitute(
        ExpenseCategoryId::from(output.id),
        ExpenseCategoryName::reconstitute(output.name),
        ExpenseCategoryDescription::reconstitute(output.description),
        output.created_at,
        output.modified_at,
    )
}

fn create_error(error: ClientError) -> CreateExpenseCategoryError {
    let failure = match &error {
        ClientError::Rpc(error) => CreateExpenseCategoryFailure::from_error(error),
        _ => None,
    };

    match failure {
        Some(CreateExpenseCategoryFailure::Name(ExpenseCategoryNameFailure::Empty)) => {
            CreateExpenseCategoryError::Name(ExpenseCategoryNameError::Empty)
        }
        Some(CreateExpenseCategoryFailure::Name(ExpenseCategoryNameFailure::TooLong)) => {
            CreateExpenseCategoryError::Name(ExpenseCategoryNameError::TooLong)
        }
        Some(CreateExpenseCategoryFailure::Name(ExpenseCategoryNameFailure::AlreadyExists)) => CreateExpenseCategoryError::AlreadyExists,
        Some(CreateExpenseCategoryFailure::Description(ExpenseCategoryDescriptionFailure::Empty)) => {
            CreateExpenseCategoryError::Description(ExpenseCategoryDescriptionError::Empty)
        }
        Some(CreateExpenseCategoryFailure::Description(ExpenseCategoryDescriptionFailure::TooLong)) => {
            CreateExpenseCategoryError::Description(ExpenseCategoryDescriptionError::TooLong)
        }
        None => CreateExpenseCategoryError::Repository(repository_error(CREATE, error)),
    }
}
