//@ check-fail
//@ edition: 2021

#![allow(dead_code)]

#[derive(Copy, Clone)]
struct S {
    a: i32,
    b: i32,
}

impl S {
    fn get_a(&{a} self) -> i32 {
        self.a
    }

    fn shared_call(&{b} self) -> i32 {
        self.get_a() //~ ERROR access is not permitted by reference type
    }

    fn full(&mut self) {
        self.a += 1;
    }

    fn mutable_call(&mut {mut b} self) {
        self.full(); //~ ERROR access is not permitted by reference type
    }
}

fn deref_read(s: &{a} S) -> i32 {
    (*s).b //~ ERROR access is not permitted by reference type
}

fn identity(s: &{a} S) -> &{a} S {
    s
}

fn returned_read(s: &{a} S) -> i32 {
    identity(s).b //~ ERROR access is not permitted by reference type
}

fn whole_copy(s: &{a} S) -> S {
    *s //~ ERROR access is not permitted by reference type
}

fn whole_assignment(s: &mut {mut a} S) {
    *s = S { a: 1, b: 2 }; //~ ERROR access is not permitted by reference type
}

fn generic_replace(s: &mut {mut a} S) {
    let _ = std::mem::replace(s, S { a: 1, b: 2 });
    //~^ ERROR access is not permitted by reference type
}

struct Nested {
    inner: S,
    other: i32,
}

fn nested_read(s: &{inner.a} Nested) -> i32 {
    (*s).inner.b //~ ERROR access is not permitted by reference type
}

fn main() {}
