use std::{fmt, sync::LazyLock};

use proc_macro::TokenStream;
use proc_macro2::{Literal, Span, TokenTree};
use quote::quote;
use syn::{
    AttrStyle, Attribute, Data, DeriveInput, Ident, Meta, MetaList, Path, Variant,
    punctuated::Punctuated, token::Comma,
};

fn error(span: &Span, message: impl fmt::Display) -> TokenStream {
    syn::Error::new(*span, message).into_compile_error().into()
}

macro_rules! error {
    ( $s:expr, $m:expr ) => {
        return Err(error($s, $m))
    };
}

const DERIVE_STR: &str = "CharEnum";
const ATTRIBUTE_STR: &str = "char";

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

struct ParsedVariants(Vec<Ident>, Vec<Literal>);
struct ParsedVariant(Ident, Literal);

fn impl_char_enum(ast: &DeriveInput) -> Result<TokenStream, TokenStream> {
    static NON_ENUM_ERROR: LazyLock<String> =
        LazyLock::new(|| format!("#[derive({})] can only be used on enums.", DERIVE_STR));

    let enum_name = &ast.ident;
    let enm = match &ast.data {
        Data::Enum(enm) => enm,
        Data::Union(u) => error!(&u.union_token.span, &*NON_ENUM_ERROR),
        Data::Struct(s) => error!(&s.struct_token.span, &*NON_ENUM_ERROR),
    };
    let ParsedVariants(idents, literals) = variants(&enm.variants)?;
    if idents.len() != literals.len() {
        error!(
            &enum_name.span(),
            format!(
                "length mismatch between variant idents and '{}' attrib literals",
                ATTRIBUTE_STR
            )
        );
    }
    if idents.is_empty() {
        return Ok(TokenStream::new());
    }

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

fn variants(v: &Punctuated<Variant, Comma>) -> Result<ParsedVariants, TokenStream> {
    let (mut idents, mut literals) = (Vec::new(), Vec::new());
    for v in v.iter() {
        let ParsedVariant(ident, literal) = variant(v)?;
        idents.push(ident);
        literals.push(literal);
    }
    Ok(ParsedVariants(idents, literals))
}

fn variant(v: &Variant) -> Result<ParsedVariant, TokenStream> {
    Ok(ParsedVariant(v.ident.clone(), variant_attrs(&v.attrs, v)?))
}

fn variant_attrs(attribs: &Vec<Attribute>, parent: &Variant) -> Result<Literal, TokenStream> {
    let mut char_attrib_literal = None;
    let mut literal_count = 0;
    for attrib in attribs {
        let lit = attrib_meta(&attrib.meta)?;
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

fn attrib_meta(meta: &Meta) -> Result<Option<Literal>, TokenStream> {
    match meta {
        Meta::List(list) => Ok(meta_list(list)?),
        Meta::Path(path) => {
            meta_non_list(path)?;
            Ok(None)
        }
        Meta::NameValue(name_value) => {
            meta_non_list(&name_value.path)?;
            Ok(None)
        }
    }
}

fn meta_list(list: &MetaList) -> Result<Option<Literal>, TokenStream> {
    let (is_char_attrib, last_ident) = meta_path(&list.path);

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

fn meta_path(path: &Path) -> (bool, Ident) {
    let mut last_ident = None;
    for (i, seg) in path.segments.iter().enumerate() {
        if i == path.segments.len() - 1 {
            last_ident = Some(seg.ident.clone());
        }
    }

    let Some(last_ident) = last_ident else {
        panic!("attribute has no idents");
    };

    (
        last_ident == ATTRIBUTE_STR && path.leading_colon.is_none() && path.segments.len() == 1,
        last_ident,
    )
}

fn meta_non_list(path: &Path) -> Result<(), TokenStream> {
    static NON_LIST_ERROR: LazyLock<String> = LazyLock::new(|| {
        format!(
            "Attribute '{}' must be 'list' type (eg. \"#[{}('a')]\")",
            ATTRIBUTE_STR, ATTRIBUTE_STR
        )
    });

    let (is_char_attrib, last_ident) = meta_path(path);
    if is_char_attrib {
        error!(&last_ident.span(), &*NON_LIST_ERROR)
    } else {
        Ok(())
    }
}
