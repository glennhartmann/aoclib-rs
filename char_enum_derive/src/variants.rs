mod attrib;

use attrib::attrs;

use proc_macro::TokenStream;
use proc_macro2::Literal;
use syn::{Ident, Variant, punctuated::Punctuated, token::Comma};

pub struct ParsedVariants(pub Vec<Ident>, pub Vec<Literal>);

pub fn variants(v: &Punctuated<Variant, Comma>) -> Result<ParsedVariants, TokenStream> {
    let (mut idents, mut literals) = (Vec::new(), Vec::new());
    for v in v.iter() {
        let ParsedVariant(ident, literal) = variant(v)?;
        idents.push(ident);
        literals.push(literal);
    }
    Ok(ParsedVariants(idents, literals))
}

struct ParsedVariant(Ident, Literal);

fn variant(v: &Variant) -> Result<ParsedVariant, TokenStream> {
    Ok(ParsedVariant(v.ident.clone(), attrs(&v.attrs, v)?))
}
