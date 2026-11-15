pub use backend_domain::expenses::ExpenseCategory;

use super::{CreateExpenseCategoryError, ExpenseCategoryDescription, ExpenseCategoryName};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewExpenseCategory {
    pub name: ExpenseCategoryName,
    pub description: ExpenseCategoryDescription,
}

impl NewExpenseCategory {
    /// # Errors
    ///
    /// Returns every [`CreateExpenseCategoryError`] for an invalid name or description.
    pub fn new(name: String, description: String) -> Result<Self, Vec<CreateExpenseCategoryError>> {
        let name = ExpenseCategoryName::try_from(name).map_err(CreateExpenseCategoryError::Name);
        let description = ExpenseCategoryDescription::try_from(description).map_err(CreateExpenseCategoryError::Description);

        match (name, description) {
            (Ok(name), Ok(description)) => Ok(Self { name, description }),
            (name, description) => Err(name.err().into_iter().chain(description.err()).collect()),
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::expenses::categories::{ExpenseCategoryDescriptionError, ExpenseCategoryNameError};

    #[test]
    fn builds_from_valid_input() {
        let category = NewExpenseCategory::new(" Food ".to_owned(), "Weekly groceries".to_owned()).unwrap();

        assert_eq!(category.name.as_str(), "Food");
        assert_eq!(category.description.as_str(), "Weekly groceries");
    }

    #[test]
    fn reports_every_invalid_field() {
        let errors = NewExpenseCategory::new(String::new(), "a".repeat(ExpenseCategoryDescription::MAX_LENGTH + 1)).unwrap_err();

        assert_eq!(
            errors,
            vec![
                CreateExpenseCategoryError::Name(ExpenseCategoryNameError::Empty),
                CreateExpenseCategoryError::Description(ExpenseCategoryDescriptionError::TooLong),
            ]
        );
    }
}
