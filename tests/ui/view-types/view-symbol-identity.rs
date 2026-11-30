//@ edition: 2021
//@ run-pass
//@ revisions: v0 legacy
//@[v0] compile-flags: -Csymbol-mangling-version=v0 -Ccodegen-units=2
//@[legacy] compile-flags: -Csymbol-mangling-version=legacy -Zunstable-options

#![allow(dead_code)]

use std::any::TypeId;

struct S {
    a: u32,
    b: u32,
    c: u32,
}

struct Outer {
    inner: S,
    other: u32,
}

#[inline(never)]
fn generic<T: 'static>() -> TypeId {
    TypeId::of::<T>()
}

fn main() {
    // A merged instance would return the other instantiation's value.
    macro_rules! check {
        ($ty:ty) => {
            assert_eq!(generic::<$ty>(), const { TypeId::of::<$ty>() })
        };
    }
    check!(&S);
    check!(&{a} S);
    check!(&{b} S);
    check!(&mut {mut a} S);
    check!(&mut {a} S);
    check!(&{inner.a} Outer);
    check!(&{inner.b} Outer);
    check!(&{a, b} S);
    check!(&{b, a} S);
    let f: fn() -> TypeId = std::hint::black_box(generic::<&{a} S>);
    assert_eq!(f(), const { TypeId::of::<&{a} S>() });
}
