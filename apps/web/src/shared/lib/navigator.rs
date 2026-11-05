use crate::shared::model::AppRoute;

pub trait Navigator: Copy + 'static {
    fn navigate(self, route: AppRoute);
}
