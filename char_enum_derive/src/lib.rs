mod variants;

use variants::{ParsedVariants, variants};

use std::{fmt, sync::LazyLock};

use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote;
use syn::{Data, DeriveInput};

/// Converts a `Span` into a compile-time error in the form of a `TokenStream`.
fn error(span: &Span, message: impl fmt::Display) -> TokenStream {
    syn::Error::new(*span, message).into_compile_error().into()
}

/// Simple helper to return an error from the middle of a function.
macro_rules! error {
    ( $s:expr, $m:expr ) => {
        return Err(error($s, $m))
    };
}

/// The name of the derive macro.
const DERIVE_STR: &str = "CharEnum";

/// The name of the attribute that indicates which character an enum variant corresponds to.
const ATTRIBUTE_STR: &str = "char";

/// Adds `From<char>` and `Display` implementations to an enum whose variants each map one-to-one
/// with a character. Often useful in Advent problems involving grids.
#[proc_macro_derive(CharEnum, attributes(char))]
pub fn char_enum_derive(input: TokenStream) -> TokenStream {
    let ast = match syn::parse(input) {
        Ok(ast) => ast,
        Err(e) => return e.into_compile_error().into(),
    };
    match impl_char_enum(&ast) {
        Ok(ts) => ts,
        Err(ts) => ts,
    }
}

/// CharEnum derive macro implementation.
fn impl_char_enum(ast: &DeriveInput) -> Result<TokenStream, TokenStream> {
    static NON_ENUM_ERROR: LazyLock<String> =
        LazyLock::new(|| format!("#[derive({})] can only be used on enums.", DERIVE_STR));

    let enum_name = &ast.ident;
    let enm = match &ast.data {
        Data::Enum(enm) => enm,
        Data::Union(u) => error!(&u.union_token.span, &*NON_ENUM_ERROR),
        Data::Struct(s) => error!(&s.struct_token.span, &*NON_ENUM_ERROR),
    };

    // This is where the main parsing happens.
    let ParsedVariants(idents, literals) = variants(&enm.variants)?;

    if idents.len() != literals.len() {
        // Should be impossible.
        error!(
            &enum_name.span(),
            format!(
                "length mismatch between variant idents and '{}' attrib literals",
                ATTRIBUTE_STR
            )
        );
    }

    // We could also refuse to compile for an empty enum. Maybe that would be better? I think this
    // is probably fine, though.
    if idents.is_empty() {
        return Ok(TokenStream::new());
    }

    // The generated code.
    let generated = quote! {
        impl From<char> for #enum_name {
            fn from(c: char) -> Self {
                match c {
                    #(
                        #literals => Self::#idents,
                    )*
                    _ => panic!("invalid input"),
                }
            }
        }

        impl std::fmt::Display for #enum_name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    #(
                        Self::#idents => write!(f, "{}", #literals)?,
                    )*
                }
                Ok(())
            }
        }
    };
    Ok(generated.into())
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_expand() {
        macrotest::expand("tests/expand/*.rs");
    }

    #[test]
    fn test_trybuild_fail() {
        trybuild::TestCases::new().compile_fail("tests/trybuild/fail/*.rs");
    }
}
