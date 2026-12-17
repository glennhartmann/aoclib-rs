enum A {
    #[char('b')]
    B,
    #[char('c')]
    C,
}
impl From<char> for A {
    fn from(c: char) -> Self {
        match c {
            'b' => Self::B,
            'c' => Self::C,
            _ => {
                ::core::panicking::panic_fmt(format_args!("invalid input"));
            }
        }
    }
}
impl std::fmt::Display for A {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::B => f.write_fmt(format_args!("{0}", 'b'))?,
            Self::C => f.write_fmt(format_args!("{0}", 'c'))?,
        }
        Ok(())
    }
}
