//@ edition: 2021
//@ run-pass
//@ revisions: current next
//@[next] compile-flags: -Znext-solver

#![feature(freeze)]
#![allow(dead_code)]

use std::cell::Cell;
use std::marker::Freeze;

struct State {
    value: String,
    cell: Cell<u32>,
}

fn copy<T: Copy>(x: T) -> (T, T) {
    (x, x)
}

fn clone<T: Clone>(x: &T) -> T {
    x.clone()
}

fn require_freeze<T: Freeze>() {}

fn clone_view(p: &{value} State) -> &{value} State {
    p.clone()
}

fn exercise(p: &{value} State) {
    let (left, right) = copy(p);
    assert_eq!(left.value, right.value);
    let explicit = <&{value} State as Clone>::clone(&p);
    assert_eq!(explicit.value, "view");
    let generic = clone(&p);
    assert_eq!(generic.value, "view");
    let mut replaced = p;
    Clone::clone_from(&mut replaced, &generic);
    assert_eq!(clone_view(replaced).value, "view");
    let closure = || p.value.len();
    let (first, second) = copy(closure);
    assert_eq!(first(), second());
    let third = clone(&closure);
    assert_eq!(third(), 4);
}

fn exercise_full(p: &{value, cell} State) {
    let (left, right) = copy(p);
    assert_eq!(left.value, right.value);
    let explicit = <&{value, cell} State as Clone>::clone(&p);
    let generic = clone(&p);
    let mut replaced = p;
    Clone::clone_from(&mut replaced, &generic);
    assert_eq!(explicit.value, replaced.value);
    assert_eq!(explicit.cell.get(), generic.cell.get());
}

fn main() {
    // Both reference kinds are Freeze even though State contains a Cell.
    require_freeze::<&{value} State>();
    require_freeze::<&{value, cell} State>();
    require_freeze::<&mut {mut value, mut cell} State>();
    require_freeze::<&{cell} State>();
    require_freeze::<&mut {mut value, cell} State>();
    require_freeze::<(&{value} State, &mut {mut cell} State)>();
    let s = State { value: "view".into(), cell: Cell::new(0) };
    exercise(&s);
    exercise_full(&s);
    let ordinary = &s;
    let (a, b) = copy(ordinary);
    assert!(std::ptr::eq(a, b));
    let cloned: &State = clone(&ordinary);
    assert!(std::ptr::eq(cloned, ordinary));
}
