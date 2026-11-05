use any_spawner::Executor;
use forms::{AsyncValidator, FieldState, Form, ValidationError, form, validate_async};
use leptos::prelude::*;
use tokio::task::LocalSet;

#[derive(Clone)]
struct Names {
    taken: &'static str,
}

fn name_available() -> AsyncValidator<String> {
    let names = expect_context::<Names>();

    validate_async(
        |name: &String| Some(name.clone()),
        move |name: String| {
            let names = names.clone();
            async move { Ok::<bool, ()>(name != names.taken) }
        },
        |available| (!available).then_some(ValidationError::Custom("name taken")),
        |()| Some(ValidationError::Custom("could not verify")),
    )
}

#[derive(Form, Clone, Default, PartialEq)]
struct Account {
    #[validate(required, async_validator = name_available)]
    name: String,
}

async fn settle() {
    for _ in 0..10 {
        Executor::tick().await;
    }
}

fn provide_names() -> Owner {
    let _ = Executor::init_tokio();
    let owner = Owner::new();
    owner.set();
    provide_context(Names { taken: "Cash" });
    owner
}

#[tokio::test]
async fn taken_name_is_invalid_after_check() {
    let _owner = provide_names();

    LocalSet::new()
        .run_until(async {
            let account = form(Account { name: "Cash".to_owned() });
            assert!(account.pending());
            assert!(!account.valid() && !account.invalid());

            settle().await;

            assert!(account.invalid());
            assert_eq!(account.name.errors(), vec![ValidationError::Custom("name taken")]);
        })
        .await;
}

#[tokio::test]
async fn free_name_is_valid_after_check() {
    let _owner = provide_names();

    LocalSet::new()
        .run_until(async {
            let account = form(Account { name: "Card".to_owned() });

            settle().await;

            assert!(account.valid());
        })
        .await;
}

#[tokio::test]
async fn async_check_waits_for_sync_rules() {
    let _owner = provide_names();

    LocalSet::new()
        .run_until(async {
            let account = form(Account::default());

            settle().await;

            assert!(!account.pending());
            assert_eq!(account.name.errors(), vec![ValidationError::Required]);
        })
        .await;
}
