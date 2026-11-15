use crate::shared::model::AppRoute;
use crate::shared::ui::{CloseButton, SheetOptions, SheetViewModel, SidenavViewModel};

#[derive(Clone, Copy)]
pub enum NavItem {
    Link(AppRoute),
    Group(&'static str, &'static [AppRoute]),
}

pub const ITEMS: [NavItem; 3] = [
    NavItem::Link(AppRoute::Home),
    NavItem::Link(AppRoute::Accounts),
    NavItem::Group("Expenses", &[AppRoute::ExpenseCategories]),
];

#[derive(Clone, Copy)]
pub struct SidebarViewModel {
    desktop: SidenavViewModel,
    mobile_sheet: SheetViewModel,
}

impl SidebarViewModel {
    #[must_use]
    pub fn new() -> Self {
        Self {
            desktop: SidenavViewModel::new(),
            mobile_sheet: SheetViewModel::new(SheetOptions {
                close_button: CloseButton::Hidden,
            }),
        }
    }

    #[must_use]
    pub fn desktop(self) -> SidenavViewModel {
        self.desktop
    }

    #[must_use]
    pub fn mobile_sheet(self) -> SheetViewModel {
        self.mobile_sheet
    }

    pub fn close_mobile(self) {
        self.mobile_sheet.close();
    }
}

impl Default for SidebarViewModel {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::lib::testing::owner;

    #[test]
    fn desktop_starts_open() {
        let _owner = owner();
        let model = SidebarViewModel::new();

        assert!(model.desktop().is_open_untracked());
    }

    #[test]
    fn mobile_sheet_starts_closed() {
        let _owner = owner();
        let model = SidebarViewModel::new();

        assert!(!model.mobile_sheet().is_open_untracked());
    }

    #[test]
    fn mobile_sheet_hides_close_button() {
        let _owner = owner();
        let model = SidebarViewModel::new();

        assert!(model.mobile_sheet().hides_close_button());
    }

    #[test]
    fn close_mobile_closes_an_open_sheet() {
        let _owner = owner();
        let model = SidebarViewModel::new();
        model.mobile_sheet().open();

        model.close_mobile();

        assert!(!model.mobile_sheet().is_open_untracked());
    }
}
