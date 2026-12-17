#[derive(char_enum_derive::CharEnum)]
enum A {
    #[char('b')]
    #[char('c')]
    B,
}
