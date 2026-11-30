//@ check-fail
//@ edition: 2021
//@ revisions: current next
//@[next] compile-flags: -Znext-solver

#![allow(dead_code)]

struct Entry {
    id: u32,
    other: u32,
}

impl Entry {
    fn id(&{id} self) -> u32 {
        self.id
    }
}

trait Source {
    type Input;
}

impl<T> Source for Option<T> {
    type Input = T;
}

fn require<S: Source, F: Fn(S::Input) -> u32>(_: S, _: F) {}

fn main() {
    let value = Entry { id: 5, other: 11 };
    let part: &{other} Entry = &value;
    require(Some(part), Entry::id);
    //[current]~^ ERROR type mismatch in function arguments
    //[next]~^^ ERROR expected a `Fn
}
