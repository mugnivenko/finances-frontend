#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldMetadata {
    pub name: String,
    pub label: String,
}

impl FieldMetadata {
    #[must_use]
    pub fn root(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            label: name.to_owned(),
        }
    }

    #[must_use]
    pub fn child(parent: &str, key: &str, label: &str) -> Self {
        Self {
            name: format!("{parent}.{key}"),
            label: label.to_owned(),
        }
    }
}
