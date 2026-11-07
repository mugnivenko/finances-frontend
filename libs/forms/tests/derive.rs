use forms::{FieldState, Form, MaxLength, Required, form};

#[derive(Form, Clone, Default, Debug, PartialEq)]
struct Address {
    #[validate(required)]
    city: String,
}

#[derive(Form, Clone, Default, Debug, PartialEq)]
struct Account {
    #[validate(required, max_length = 5)]
    name: String,
    #[form(label = "Account type")]
    r#type: String,
    #[form(nested)]
    address: Address,
}

#[test]
fn name_is_path_and_label_defaults_to_title_case() {
    let account = form(Account::default());

    assert_eq!(account.address.city.name(), "account.address.city");
    assert_eq!(account.address.city.label(), "City");
    assert_eq!(account.r#type.name(), "account.type");
    assert_eq!(account.r#type.label(), "Account type");
}

#[test]
fn validators_register_metadata() {
    let account = form(Account::default());

    assert!(account.name.metadata::<Required>());
    assert_eq!(account.name.metadata::<MaxLength>(), Some(5));
    assert!(!account.r#type.metadata::<Required>());
}

#[test]
fn invalid_until_nested_field_is_valid() {
    let account = form(Account {
        name: "Cash".to_owned(),
        ..Account::default()
    });
    assert!(account.invalid());

    account.address.city.set("Riga".to_owned());
    assert!(account.valid());
}

#[test]
fn nested_write_updates_root_value() {
    let account = form(Account::default());

    account.name.set("Cash".to_owned());
    account.address.city.set("Riga".to_owned());

    assert_eq!(
        account.value(),
        Account {
            name: "Cash".to_owned(),
            address: Address {
                city: "Riga".to_owned(),
            },
            ..Account::default()
        }
    );
}

#[test]
fn root_reset_updates_children() {
    let account = form(Account::default());

    account.reset(Some(Account {
        name: "Card".to_owned(),
        address: Address {
            city: "Oslo".to_owned(),
        },
        ..Account::default()
    }));

    assert_eq!(account.address.city.value(), "Oslo");
}

#[test]
fn mark_as_touched_reaches_nested_fields() {
    let account = form(Account::default());

    account.mark_as_touched();

    assert!(account.address.city.touched());
}
