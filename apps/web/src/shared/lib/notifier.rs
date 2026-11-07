pub trait Notifier: Copy + 'static {
    fn success(self, title: &str, description: &str);

    fn error(self, title: &str, description: &str);
}
