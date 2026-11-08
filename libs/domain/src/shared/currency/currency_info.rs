#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CurrencyInfo {
    code: String,
    label: String,
}

impl CurrencyInfo {
    #[must_use]
    pub fn new(code: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            label: label.into(),
        }
    }

    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }
}
