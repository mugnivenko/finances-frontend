use crate::shared::ui::SonnerViewModel;
use crate::widgets::header::BreadcrumbsViewModel;

#[derive(Clone, Copy)]
pub struct AppServices {
    pub notifier: SonnerViewModel,
    pub breadcrumbs: BreadcrumbsViewModel,
}
