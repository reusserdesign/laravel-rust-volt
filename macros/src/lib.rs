//! The procedural macro of [laravel-rust-volt](https://github.com/reusserdesign/laravel-rust-volt).
//! Use it through the `volt` crate, which re-exports it as `volt::component!`.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Expr, Ident, ImplItem, LitStr, Token, Type, Visibility, braced, parenthesized};

/// Defines a Volt component: its state, settings, actions, hooks, and template in one place, as
/// a Volt file does in PHP.
///
/// ```ignore
/// volt::component! {
///     pub Counter("counter") {
///         state {
///             count: i64 = 0,
///         }
///
///         template = r#"<div>{{ count }} <button wire:click="increment">+</button></div>"#;
///
///         pub fn increment(&mut self) {
///             self.count += 1;
///         }
///     }
/// }
/// ```
///
/// It defines the struct `Counter`, whose fields are the state, a `Default` with the given
/// values, a Livewire component whose methods are the ones written here, and
/// `Counter::definition()`, which registers it as `counter`.
#[proc_macro]
pub fn component(input: TokenStream) -> TokenStream {
    let component = syn::parse_macro_input!(input as Component);
    expand(component).into()
}

struct Field {
    attrs: Vec<Attribute>,
    name: Ident,
    ty: Type,
    default: Option<Expr>,
}

struct Component {
    attrs: Vec<Attribute>,
    vis: Visibility,
    ident: Ident,
    name: LitStr,
    fields: Vec<Field>,
    settings: Vec<(Ident, Option<Expr>)>,
    items: Vec<ImplItem>,
}

const SETTINGS: &[&str] = &["layout", "title", "view", "template", "placeholder", "lazy"];

impl Parse for Component {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let attrs = input.call(Attribute::parse_outer)?;
        let vis: Visibility = input.parse()?;
        let ident: Ident = input.parse()?;
        let name_content;
        parenthesized!(name_content in input);
        let name: LitStr = name_content.parse()?;
        let body;
        braced!(body in input);

        let mut fields = Vec::new();
        let mut settings = Vec::new();
        let mut items = Vec::new();
        let mut seen_state = false;
        while !body.is_empty() {
            let fork = body.fork();
            let _ = fork.call(Attribute::parse_outer);
            if fork.peek(Ident) && !fork.peek2(Token![!]) {
                let word: Ident = fork.parse()?;
                let word = word.to_string();
                if word == "state" && fork.peek(syn::token::Brace) {
                    if seen_state {
                        return Err(body.error("a Volt component has one `state` block"));
                    }
                    seen_state = true;
                    let _: Ident = body.parse()?;
                    let content;
                    braced!(content in body);
                    while !content.is_empty() {
                        let attrs = content.call(Attribute::parse_outer)?;
                        let name: Ident = content.parse()?;
                        content.parse::<Token![:]>()?;
                        let ty: Type = content.parse()?;
                        let default = if content.peek(Token![=]) {
                            content.parse::<Token![=]>()?;
                            Some(content.parse::<Expr>()?)
                        } else {
                            None
                        };
                        fields.push(Field {
                            attrs,
                            name,
                            ty,
                            default,
                        });
                        if content.is_empty() {
                            break;
                        }
                        content.parse::<Token![,]>()?;
                    }
                    continue;
                }
                if SETTINGS.contains(&word.as_str()) && (fork.peek(Token![=]) || fork.peek(Token![;])) {
                    let setting: Ident = body.parse()?;
                    let value = if body.peek(Token![=]) {
                        body.parse::<Token![=]>()?;
                        Some(body.parse::<Expr>()?)
                    } else {
                        None
                    };
                    body.parse::<Token![;]>()?;
                    settings.push((setting, value));
                    continue;
                }
            }
            items.push(body.parse::<ImplItem>()?);
        }

        Ok(Self {
            attrs,
            vis,
            ident,
            name,
            fields,
            settings,
            items,
        })
    }
}

fn expand(component: Component) -> TokenStream2 {
    let Component {
        attrs,
        vis,
        ident,
        name,
        fields,
        settings,
        items,
    } = component;

    let validates = fields
        .iter()
        .any(|field| field.attrs.iter().any(|attr| attr.path().is_ident("validate")));
    let validate = validates.then(|| quote! { ::laravel::validation::Validate, });

    let declarations = fields.iter().map(|field| {
        let Field { attrs, name, ty, .. } = field;
        quote! { #(#attrs)* pub #name: #ty }
    });
    let defaults = fields.iter().map(|field| {
        let name = &field.name;
        match &field.default {
            // Text gets the field's string type; other values are written as the field's own.
            Some(
                default @ Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(_), ..
                }),
            ) => {
                quote! { #name: ::core::convert::Into::into(#default) }
            }
            Some(default) => quote! { #name: #default },
            None => quote! { #name: ::core::default::Default::default() },
        }
    });

    let mut options = Vec::new();
    let mut placeholder = None;
    for (setting, value) in &settings {
        let key = setting.to_string();
        match (key.as_str(), value) {
            ("lazy", None) => options.push(quote! { lazy }),
            ("placeholder", Some(markup)) => placeholder = Some(markup.clone()),
            (_, Some(value)) => options.push(quote! { #setting = #value }),
            (_, None) => {
                let message = format!("`{key}` takes a value, as `{key} = \"...\";`");
                return syn::Error::new_spanned(setting, message).into_compile_error();
            }
        }
    }
    let placeholder_fn = placeholder.map(|markup| {
        quote! {
            fn placeholder(&self) -> ::livewire::Render {
                ::livewire::Render::Html(::std::string::ToString::to_string(#markup))
            }
        }
    });
    let definition_doc = format!(
        "The definition of the `{}` component, to register with Livewire.",
        name.value()
    );
    let definition = format_ident!("definition");

    quote! {
        #(#attrs)*
        #[derive(::volt::__private::serde::Serialize, ::volt::__private::serde::Deserialize, ::livewire::Properties, #validate)]
        #[serde(crate = "::volt::__private::serde")]
        #vis struct #ident {
            #(#declarations,)*
        }

        impl ::core::default::Default for #ident {
            fn default() -> Self {
                Self {
                    #(#defaults,)*
                }
            }
        }

        #[::livewire::component(#(#options),*)]
        impl #ident {
            #(#items)*

            #placeholder_fn
        }

        impl #ident {
            #[doc = #definition_doc]
            #[must_use]
            #vis fn #definition() -> ::livewire::Definition {
                ::livewire::define::<Self>(#name)
            }
        }
    }
}
