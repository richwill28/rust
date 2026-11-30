//@ check-fail
//@ edition: 2021

#![allow(dead_code)]

struct S {
    a: i32,
    b: i32,
}

struct Other {
    a: i32,
}

impl S {
    fn read(&{a} self) -> i32 {
        self.a
    }

    fn get(&{a} self) -> &i32 {
        &self.a
    }

    fn write(&mut {mut a} self) {
        self.a += 1;
    }
}

fn nested(_: &&{a} S) {}

fn main() {
    let _: fn(&Other) -> i32 = S::read; //~ ERROR mismatched types
    let _: fn(&S) = S::write; //~ ERROR mismatched types
    let _: fn(&{b} S) -> i32 = S::read; //~ ERROR mismatched types
    let _: fn(&S) -> &'static i32 = S::get; //~ ERROR mismatched types
    let _: fn(&&S) = nested; //~ ERROR mismatched types
}
