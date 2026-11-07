use heck::ToTitleCase;
use proc_macro2::TokenStream;
use quote::quote;
use syn::ext::IdentExt;
use syn::{Error, Expr, Field, Ident, LitStr, Path, Type, Visibility};

pub struct FormField<'a> {
    pub vis: &'a Visibility,
    pub name: &'a Ident,
    ty: &'a Type,
    nested: bool,
    label: String,
    validators: Vec<TokenStream>,
    async_validators: Vec<TokenStream>,
    metadata: Vec<TokenStream>,
}

impl<'a> FormField<'a> {
    pub fn parse(field: &'a Field) -> syn::Result<Self> {
        let name = field
            .ident
            .as_ref()
            .ok_or_else(|| Error::new_spanned(field, "Form requires named fields"))?;
        let mut nested = false;
        let mut label = name.unraw().to_string().to_title_case();
        let mut validators = Vec::new();
        let mut async_validators = Vec::new();
        let mut metadata = Vec::new();

        for attr in &field.attrs {
            if attr.path().is_ident("form") {
                attr.parse_nested_meta(|meta| {
                    if meta.path.is_ident("nested") {
                        nested = true;
                        return Ok(());
                    }
                    if meta.path.is_ident("label") {
                        label = meta.value()?.parse::<LitStr>()?.value();
                        return Ok(());
                    }
                    Err(meta.error("unknown form attribute"))
                })?;
            } else if attr.path().is_ident("validate") {
                attr.parse_nested_meta(|meta| {
                    if meta.path.is_ident("required") {
                        validators.push(quote!(::forms::required()));
                        metadata.push(quote!(add_metadata_rule::<::forms::Required>(true)));
                        return Ok(());
                    }
                    if meta.path.is_ident("min_length") {
                        let limit: Expr = meta.value()?.parse()?;
                        validators.push(quote!(::forms::min_length(#limit)));
                        metadata.push(quote!(add_metadata_rule::<::forms::MinLength>(::std::option::Option::Some(#limit))));
                        return Ok(());
                    }
                    if meta.path.is_ident("max_length") {
                        let limit: Expr = meta.value()?.parse()?;
                        validators.push(quote!(::forms::max_length(#limit)));
                        metadata.push(quote!(add_metadata_rule::<::forms::MaxLength>(::std::option::Option::Some(#limit))));
                        return Ok(());
                    }
                    if meta.path.is_ident("custom") {
                        let check: Path = meta.value()?.parse()?;
                        validators.push(quote!(::forms::validate(#check)));
                        return Ok(());
                    }
                    if meta.path.is_ident("async_validator") {
                        let factory: Path = meta.value()?.parse()?;
                        async_validators.push(quote!(#factory()));
                        return Ok(());
                    }
                    Err(meta.error("unknown validator"))
                })?;
            }
        }

        if nested && !(validators.is_empty() && async_validators.is_empty()) {
            return Err(Error::new_spanned(field, "validators are not supported on nested forms"));
        }

        Ok(Self {
            vis: &field.vis,
            name,
            ty: &field.ty,
            nested,
            label,
            validators,
            async_validators,
            metadata,
        })
    }

    pub fn form_type(&self) -> TokenStream {
        let ty = self.ty;

        if self.nested {
            quote!(<#ty as ::forms::Form>::Fields)
        } else {
            quote!(::forms::FieldNode<#ty>)
        }
    }

    pub fn constructor(&self, model: &Ident) -> TokenStream {
        let name = self.name;
        let key = name.unraw().to_string();
        let label = &self.label;
        let validators = &self.validators;
        let async_validators = &self.async_validators;
        let metadata = &self.metadata;
        let child = quote! {
            {
                let mut logic = ::forms::LogicNodeBuilder::new();
                #( logic.add_sync_error_rule(#validators); )*
                #( logic.add_async_error_rule(#async_validators); )*
                #( logic.#metadata; )*

                ::forms::FieldNode::child(
                    node,
                    #key,
                    #label,
                    |model: &#model| ::std::clone::Clone::clone(&model.#name),
                    |model: &mut #model, value| model.#name = value,
                    logic.build(),
                )
            }
        };

        if self.nested {
            let ty = self.ty;
            quote!(<#ty as ::forms::Form>::fields(#child))
        } else {
            child
        }
    }
}
