#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValidationError {
    Required,
    MinLength(usize),
    MaxLength(usize),
    Custom(&'static str),
    Server(String),
}

pub type Validator<T> = Box<dyn Fn(&T) -> Option<ValidationError> + Send + Sync>;

#[must_use]
pub fn required<T: AsRef<str> + 'static>() -> Validator<T> {
    Box::new(|value: &T| value.as_ref().trim().is_empty().then_some(ValidationError::Required))
}

#[must_use]
pub fn min_length<T: AsRef<str> + 'static>(min: usize) -> Validator<T> {
    Box::new(move |value: &T| (value.as_ref().chars().count() < min).then_some(ValidationError::MinLength(min)))
}

#[must_use]
pub fn max_length<T: AsRef<str> + 'static>(max: usize) -> Validator<T> {
    Box::new(move |value: &T| (value.as_ref().chars().count() > max).then_some(ValidationError::MaxLength(max)))
}

pub fn validate<T: 'static>(check: impl Fn(&T) -> Option<ValidationError> + Send + Sync + 'static) -> Validator<T> {
    Box::new(check)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_rejects_blank() {
        let validator = required::<String>();

        assert_eq!(validator(&"  ".to_owned()), Some(ValidationError::Required));
        assert_eq!(validator(&"Cash".to_owned()), None);
    }

    #[test]
    fn min_length_counts_chars() {
        let validator = min_length::<String>(3);

        assert_eq!(validator(&"ab".to_owned()), Some(ValidationError::MinLength(3)));
        assert_eq!(validator(&"абв".to_owned()), None);
    }

    #[test]
    fn max_length_counts_chars() {
        let validator = max_length::<String>(3);

        assert_eq!(validator(&"abcd".to_owned()), Some(ValidationError::MaxLength(3)));
        assert_eq!(validator(&"абв".to_owned()), None);
    }
}
