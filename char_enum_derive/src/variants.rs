mod attrib;

use attrib::attrs;

use proc_macro::TokenStream;
use proc_macro2::Literal;
use syn::{Ident, Variant, punctuated::Punctuated, token::Comma};

/// Simple pair for a return value. Ideally this would be a `Vec<(Ident, Literal)>`, but that
/// doesn't seem to work so well with `quote!()`. The second item (`Vec<Literal>`) is `char`
/// literals.
pub struct ParsedVariants(pub Vec<Ident>, pub Vec<Literal>);

/// Parses the list of variants in the enum.
pub fn variants(v: &Punctuated<Variant, Comma>) -> Result<ParsedVariants, TokenStream> {
    let (mut idents, mut literals) = (Vec::new(), Vec::new());
    for v in v.iter() {
        let ParsedVariant(ident, literal) = variant(v)?;
        idents.push(ident);
        literals.push(literal);
    }
    Ok(ParsedVariants(idents, literals))
}

/// Single pair of an enum variant `Ident` and a `char` `Literal`.
struct ParsedVariant(Ident, Literal);

/// Parse a single variant.
fn variant(v: &Variant) -> Result<ParsedVariant, TokenStream> {
    Ok(ParsedVariant(v.ident.clone(), attrs(&v.attrs, v)?))
}
