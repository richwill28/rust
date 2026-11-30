//@ edition: 2021
//@ run-pass
//@ aux-build: view_symbol_identity.rs
//@ compile-flags: -Csymbol-mangling-version=v0 -Ccodegen-units=2

extern crate view_symbol_identity;
use std::any::TypeId;

use view_symbol_identity::{S, generic};

fn main() {
    let expected = const { [TypeId::of::<&S>(), TypeId::of::<&{a} S>()] };
    assert_eq!(view_symbol_identity::from_auxiliary(), expected);
    assert_eq!([generic::<&S>(), generic::<&{a} S>()], expected);
}
