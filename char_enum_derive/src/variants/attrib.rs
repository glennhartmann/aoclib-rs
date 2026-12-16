mod meta;

use crate::{ATTRIBUTE_STR, error};
use meta::meta;

use proc_macro::TokenStream;
use proc_macro2::Literal;
use syn::{AttrStyle, Attribute, Variant};

// Not sure how to import this from `lib.rs`.
/// Simple helper to return an error from the middle of a function.
macro_rules! error {
    ( $s:expr, $m:expr ) => {
        return Err(error($s, $m))
    };
}

/// Parses a list of attributes for a single variant and returns the `char` `Literal` associated
/// with the variant. `parent` is just passed in for errors.
pub fn attrs(attribs: &Vec<Attribute>, parent: &Variant) -> Result<Literal, TokenStream> {
    let mut char_attrib_literal = None;
    let mut literal_count = 0;
    for attrib in attribs {
        let lit = meta(&attrib.meta)?;
        let Some(lit) = lit else {
            continue;
        };
        // Ideally we could enforce the type of this literal...

        if attrib.style != AttrStyle::Outer {
            error!(
                &lit.span(),
                format!("{} attributes must be 'Outer' type", ATTRIBUTE_STR)
            );
        }

        char_attrib_literal = Some(lit);
        literal_count += 1;
    }

    let wrong_num_attrib_err = || {
        error!(
            &parent.ident.span(),
            format!(
                "each variant must have exactly 1 #[{}] attribute",
                ATTRIBUTE_STR
            )
        );
    };

    let Some(char_attrib_literal) = char_attrib_literal else {
        return wrong_num_attrib_err();
    };

    if literal_count != 1 {
        return wrong_num_attrib_err();
    }

    Ok(char_attrib_literal)
}
