use astatine_derive::EnumTry;
use derive_more::{Display, Error};
use miette::IntoDiagnostic;

#[derive(Debug, Display, Error)]
enum Error {
    #[display("Failed to convert to {_0}")]
    Variant(#[error(not(source))] &'static str),
}

#[allow(dead_code)]
#[derive(Debug, EnumTry)]
#[error(Error, Variant)]
enum MyEnum {
    Foo { value: String },
    Bar { thing: &'static str },
    Baz(String),
    Qux { lhs: String, rhs: String },
    Quux,

    SkibidiToilet,
}

fn main() -> miette::Result<()> {
    let (lhs, rhs) = MyEnum::Qux {
        lhs: "hello".to_string(),
        rhs: "world".to_string(),
    }
    .try_into_qux()
    .into_diagnostic()?;

    println!("({lhs}, {rhs})");

    let err = MyEnum::Baz("frankly, I don't give a shite".to_string())
        .try_into_bar()
        .unwrap_err();

    println!("{err:?}");

    let err = MyEnum::Quux.try_as_skibidi_toilet().unwrap_err();

    eprintln!("{err}");

    Ok(())
}
