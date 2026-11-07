use crate::shared::lib::Notifier;
use crate::shared::ui::{SonnerViewModel, ToastType};

impl Notifier for SonnerViewModel {
    fn success(self, title: &str, description: &str) {
        self.show(ToastType::Success, title, description);
    }

    fn error(self, title: &str, description: &str) {
        self.show(ToastType::Error, title, description);
    }
}
