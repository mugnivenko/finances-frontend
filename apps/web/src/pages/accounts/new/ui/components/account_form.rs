use domain::accounts::AccountRepository;
use forms::{FieldNode, FieldState};
use leptos::ev::SubmitEvent;
use leptos::prelude::*;

use super::super::super::{CreateAccount, CreateAccountViewModel};
use crate::shared::lib::Notifier;
use crate::shared::model::AppRoute;
use crate::shared::ui::{Button, ButtonVariant, FormCombobox, FormErrors, FormField, FormSelect, ListOption, Spinner};

#[component]
pub fn AccountForm<Repository: AccountRepository + Clone + Send + Sync + 'static, Notifications: Notifier>(
    model: CreateAccountViewModel<Repository, Notifications>,
) -> impl IntoView {
    let form = model.form();
    let account: FieldNode<CreateAccount> = *form;
    let kinds = model.kinds();
    let kind_options = move || {
        kinds
            .get()
            .into_iter()
            .map(|kind| ListOption {
                value: kind.code().to_owned(),
                label: kind.label().to_owned(),
            })
            .collect::<Vec<_>>()
    };
    let currencies = model.currencies();
    let currency_options = move || {
        currencies
            .get()
            .into_iter()
            .map(|currency| ListOption {
                value: currency.code().to_owned(),
                label: currency.label().to_owned(),
            })
            .collect::<Vec<_>>()
    };
    let submitting = move || form.submitting();
    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        model.submit();
    };

    view! {
        <form class="flex flex-col gap-4 max-w-sm" novalidate on:submit=submit>
            <FormErrors form=account />
            <FormField field=form.name />
            <FormSelect field=form.kind items=kind_options placeholder="Select kind..." />
            <FormCombobox
                field=form.currency
                items=currency_options
                placeholder="Select currency..."
                search_placeholder="Search currency..."
                empty="No currency found."
            />
            <div class="flex justify-end gap-2">
                <Button variant=ButtonVariant::Outline href=AppRoute::Accounts.path()>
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
