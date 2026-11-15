use domain::RepositoryError;

pub trait Notifier: Copy + 'static {
    fn success(self, title: &str, description: &str);

    fn error(self, title: &str, description: &str);

    fn repository_error(self, error: &RepositoryError) {
        match error {
            RepositoryError::Unavailable => self.error("Service unavailable", "Please try again later"),
            RepositoryError::Storage(_) => self.error("Something went wrong", "Please try again"),
        }
    }
}
