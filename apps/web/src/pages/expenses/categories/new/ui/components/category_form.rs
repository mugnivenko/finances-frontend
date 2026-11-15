use forms::{FieldNode, FieldState};
use leptos::ev::SubmitEvent;
use leptos::prelude::*;

use domain::expenses::categories::ExpenseCategoryRepository;

use super::super::super::model::{CreateCategory, CreateCategoryViewModel};
use crate::shared::lib::{Navigator, Notifier};
use crate::shared::ui::{Button, ButtonVariant, FormErrors, FormField, Spinner};

#[component]
pub fn CategoryForm<
    Repository: ExpenseCategoryRepository + Clone + Send + Sync + 'static,
    Notifications: Notifier,
    Navigation: Navigator + Send + Sync,
>(
    model: CreateCategoryViewModel<Repository, Notifications, Navigation>,
) -> impl IntoView {
    let form = model.form();
    let category: FieldNode<CreateCategory> = *form;
    let submitting = move || form.submitting();
    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        model.submit();
    };
    let cancel = move |_| model.cancel();

    view! {
        <form class="flex flex-col gap-4 max-w-sm" novalidate on:submit=submit>
            <FormErrors form=category />
            <FormField field=form.name />
            <FormField field=form.description />
            <div class="flex justify-end gap-2">
                <Button variant=ButtonVariant::Outline attr:r#type="button" on:click=cancel>
                    "Cancel"
                </Button>
                <Button attr:r#type="submit" attr:disabled=submitting>
                    <Show when=submitting>
                        <Spinner />
                    </Show>
                    "Create"
                </Button>
            </div>
        </form>
    }
}
