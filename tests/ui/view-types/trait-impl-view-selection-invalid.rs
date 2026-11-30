//@ edition: 2021

#![allow(dead_code)]

struct State {
    a: u32,
    b: u32,
}

trait Selected {}
impl Selected for &{a} State {}

fn require<T: Selected>() {}

fn main() {
    require::<&State>(); //~ ERROR E0277
    require::<&{b} State>(); //~ ERROR E0277
}
