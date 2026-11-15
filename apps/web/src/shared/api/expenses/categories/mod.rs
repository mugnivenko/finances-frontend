use contracts::expenses::{
    CreateExpenseCategoryFailure, CreateExpenseCategoryInput, ExpenseCategoryDescriptionFailure, ExpenseCategoryNameFailure,
    ExpenseCategoryOutput,
};
use orpc_client::ClientError;

use domain::expenses::categories::{
    CreateExpenseCategoryError, ExpenseCategory, ExpenseCategoryDescription, ExpenseCategoryDescriptionError, ExpenseCategoryId,
    ExpenseCategoryName, ExpenseCategoryNameError, ExpenseCategoryRepository, NewExpenseCategory,
};

use crate::shared::api::ApiClient;
use crate::shared::api::client::repository_error;

const CREATE: &str = "expenses.categories.create";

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
        Some(CreateExpenseCategoryFailure::Name(failure)) => CreateExpenseCategoryError::Name(name_failure(failure)),
        Some(CreateExpenseCategoryFailure::Description(failure)) => {
            CreateExpenseCategoryError::Description(description_failure(failure))
        }
        None => CreateExpenseCategoryError::Repository(repository_error(CREATE, error)),
    }
}

const fn name_failure(failure: ExpenseCategoryNameFailure) -> ExpenseCategoryNameError {
    match failure {
        ExpenseCategoryNameFailure::Empty => ExpenseCategoryNameError::Empty,
        ExpenseCategoryNameFailure::TooLong => ExpenseCategoryNameError::TooLong,
    }
}

const fn description_failure(failure: ExpenseCategoryDescriptionFailure) -> ExpenseCategoryDescriptionError {
    match failure {
        ExpenseCategoryDescriptionFailure::Empty => ExpenseCategoryDescriptionError::Empty,
        ExpenseCategoryDescriptionFailure::TooLong => ExpenseCategoryDescriptionError::TooLong,
    }
}
