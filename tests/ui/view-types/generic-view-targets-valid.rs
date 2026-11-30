//@ edition: 2021
//@ run-pass

#![allow(dead_code)]

struct S {
    a: i32,
    b: i32,
}

type Alias = S;

fn alias(x: &{a} Alias) -> i32 {
    x.a
}

impl S {
    fn field(&{a} self) -> i32 {
        self.a
    }

    fn explicit_self(x: &{a} Self) -> i32 {
        x.a
    }
}

struct Generic<T> {
    a: T,
    b: i32,
}

fn concrete_generic<T>(x: &{a} Generic<T>) -> &T {
    &x.a
}

fn main() {
    let s = S { a: 3, b: 4 };
    assert_eq!(alias(&s), 3);
    assert_eq!(s.field(), 3);
    assert_eq!(S::explicit_self(&s), 3);
    assert_eq!(*concrete_generic(&Generic { a: 5, b: 6 }), 5);
}
