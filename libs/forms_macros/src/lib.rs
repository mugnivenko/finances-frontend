mod field;

use heck::ToSnakeCase;
use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Error, Fields, parse_macro_input};

use field::FormField;

#[proc_macro_derive(Form, attributes(validate, form))]
pub fn derive_form(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    expand(&input).unwrap_or_else(Error::into_compile_error).into()
}

fn expand(input: &DeriveInput) -> syn::Result<TokenStream2> {
    let Data::Struct(data) = &input.data else {
        return Err(Error::new_spanned(&input.ident, "Form can only be derived for structs"));
    };
    let Fields::Named(struct_fields) = &data.fields else {
        return Err(Error::new_spanned(&input.ident, "Form requires named fields"));
    };

    let model = &input.ident;
    let vis = &input.vis;
    let form = format_ident!("{model}Form");
    let form_name = model.to_string().to_snake_case();

    let fields = struct_fields.named.iter().map(FormField::parse).collect::<syn::Result<Vec<_>>>()?;
    let names: Vec<_> = fields.iter().map(|field| field.name).collect();
    let field_vis = fields.iter().map(|field| field.vis);
    let field_types = fields.iter().map(FormField::form_type);
    let constructors = fields.iter().map(|field| field.constructor(model));

    Ok(quote! {
        #[derive(Clone, Copy)]
        #vis struct #form {
            node: ::forms::FieldNode<#model>,
            #( #field_vis #names: #field_types, )*
        }

        impl ::forms::Form for #model {
            const NAME: &'static str = #form_name;

            type Fields = #form;

            fn fields(node: ::forms::FieldNode<Self>) -> #form {
                #form {
                    node,
                    #( #names: #constructors, )*
                }
            }
        }

        impl ::std::ops::Deref for #form {
            type Target = ::forms::FieldNode<#model>;

            fn deref(&self) -> &Self::Target {
                &self.node
            }
        }
    })
}
