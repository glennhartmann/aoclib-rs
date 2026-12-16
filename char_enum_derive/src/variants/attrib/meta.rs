use crate::{ATTRIBUTE_STR, error};

use std::sync::LazyLock;

use proc_macro::TokenStream;
use proc_macro2::{Ident, Literal, TokenTree};
use syn::{Meta, MetaList, Path};

// Not sure how to import this from `lib.rs`.
/// Simple helper to return an error from the middle of a function.
macro_rules! error {
    ( $s:expr, $m:expr ) => {
        return Err(error($s, $m))
    };
}

/// Parses an attribute `Meta`. Returns a `char` `Literal` if it's the correct attribute, otherwise
/// `None`.
pub fn meta(meta: &Meta) -> Result<Option<Literal>, TokenStream> {
    match meta {
        Meta::List(lst) => Ok(list(lst)?),
        Meta::Path(path) => Ok(non_list(path)?),
        Meta::NameValue(name_value) => Ok(non_list(&name_value.path)?),
    }
}

/// Parses an attribute `MetaList`. Returns a `char` `Literal` if it's the correct attribute,
/// otherwise `None`.
fn list(list: &MetaList) -> Result<Option<Literal>, TokenStream> {
    let (is_char_attrib, last_ident) = path(&list.path);

    if !is_char_attrib {
        return Ok(None);
    }

    let mut token_count = 0;
    let mut literal = None;
    for token in list.tokens.clone() {
        token_count += 1;

        match token {
            TokenTree::Literal(lit) => literal = Some(lit),
            _ => error!(
                &last_ident.span(),
                format!(
                    "argument to the '{}' attribute must be a single literal",
                    ATTRIBUTE_STR
                )
            ),
        }
    }

    if token_count != 1 {
        error!(
            &last_ident.span(),
            format!(
                "expected exactly 1 token in '{}' attribute meta list",
                ATTRIBUTE_STR
            )
        );
    }

    Ok(Some(literal.unwrap()))
}

/// Parses an attribute meta `Path`. Returns a bool indicating whether this is the `char`
/// attribute, and the last `Ident` in the path, for error reporting purposes.
fn path(path: &Path) -> (bool, Ident) {
    let mut last_ident = None;
    for (i, seg) in path.segments.iter().enumerate() {
        if i == path.segments.len() - 1 {
            last_ident = Some(seg.ident.clone());
        }
    }

    let Some(last_ident) = last_ident else {
        // Not sure if this is possible or not. Maybe I should have a better error just in case?
        panic!("attribute has no idents");
    };

    (
        last_ident == ATTRIBUTE_STR && path.leading_colon.is_none() && path.segments.len() == 1,
        last_ident,
    )
}

/// Parse a non-`Meta::List` attribute meta. Just checks the `Path` to make sure it's not `char`.
/// Throws an error if it is.
fn non_list(pth: &Path) -> Result<Option<Literal>, TokenStream> {
    static NON_LIST_ERROR: LazyLock<String> = LazyLock::new(|| {
        format!(
            "Attribute '{}' must be 'list' type (eg. \"#[{}('a')]\")",
            ATTRIBUTE_STR, ATTRIBUTE_STR
        )
    });

    let (is_char_attrib, last_ident) = path(pth);
    if is_char_attrib {
        error!(&last_ident.span(), &*NON_LIST_ERROR)
    } else {
        Ok(None)
    }
}
