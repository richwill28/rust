//@ edition: 2021
//@ revisions: current next
//@[next] compile-flags: -Znext-solver

#![feature(freeze)]
#![allow(dead_code)]

use std::cell::{Cell, UnsafeCell};
use std::marker::Freeze;

struct State {
    value: String,
    other: u32,
}

trait WholeReference {}
impl WholeReference for &State {}

fn require_copy<T: Copy>() {}

fn require_clone<T: Clone>() {}

fn require_freeze<T: Freeze>() {}

fn require_whole<T: WholeReference>() {}

fn main() {
    require_copy::<&mut {mut value} State>(); //~ ERROR the trait bound
    require_clone::<&mut {mut value} State>(); //~ ERROR the trait bound
    require_copy::<&mut {mut value, mut other} State>(); //~ ERROR the trait bound
    require_clone::<&mut {mut value, mut other} State>(); //~ ERROR the trait bound
    require_freeze::<Cell<u32>>(); //~ ERROR the trait bound
    require_freeze::<UnsafeCell<u32>>(); //~ ERROR the trait bound
    require_whole::<&{value} State>(); //~ ERROR the trait bound
}
