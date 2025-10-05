extern crate proc_macro;
use proc_macro::TokenStream;
use quote::{quote, ToTokens};
use syn::{parse_macro_input, DeriveInput,Data};
#[proc_macro_derive(MakeFieldsMetadata, attributes(column))]
pub fn make_fields_metadata_derive(input: TokenStream) -> TokenStream
{
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let fields = if let Data::Struct(data) = &input.data {
        &data.fields
    } else {
        panic!("MakeFieldsMetadata can only be derived for structs!");
    };
    let field_metadata: Vec<_> = fields.iter().map(|field|{
        let field_name = field.ident.as_ref().unwrap();
        let mut column_name = field_name.to_string();
        let mut is_key = false;
        let mut is_required = false;
        for attr in &field.attrs {
            if attr.path().is_ident("column") {
                let attr_tokens = attr.to_token_stream().to_string();
                if attr_tokens.contains("name") {
                    if let Some(start) = attr_tokens.find("name = \"") {
                        let name_part = &attr_tokens[start + 8..];
                        if let Some(end) = name_part.find('"') {
                            column_name = name_part[..end].to_string();
                        }
                    }
                }
                if attr_tokens.contains("primary_key") {
                    is_key = true;
                }
                if attr_tokens.contains("required") {
                    is_required = true;
                }
            }
        }
        quote! {
            MetadataColumn {
                name: #column_name.to_string(),
                is_key: #is_key,
                is_required: #is_required
            }
        }
    }).collect();
    let expanded = quote! { 
        impl MakeFieldsMetadata for #name {
            fn make_fields_metadata() -> Vec<MetadataColumn> {
                vec![#(#field_metadata),*]
            }
        }
    };
    TokenStream::from(expanded)
}
#[proc_macro_derive(EntityValues, attributes(column))]
pub fn entity_values_derive(input : TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let fields = if let Data::Struct(data) = &input.data {
        &data.fields
    }else {
        panic!("EntityValues can only be derived for structs");
    };
    let value_extractors: Vec<_> = fields.iter().map(|field|{
        let field_name = field.ident.as_ref().unwrap();
        let field_type = &field.ty;
        quote! {
            if std::any::TypeId::of::<#field_type>() == std::any::TypeId::of::<String>() {
                format!("'{}'",self.#field_name)
            } else {
                self.#field_name.to_string()
            }
        }
    }).collect();
    let expanded = quote!{
        impl EntityValues for #name {
            fn get_sql_values(&self) -> Vec<String>{
                vec![#(#value_extractors),*]
            }
        }
    };
    TokenStream::from(expanded)
}
