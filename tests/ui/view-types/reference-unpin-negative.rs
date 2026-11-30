//@ check-fail

#![allow(dead_code)]

use std::marker::PhantomPinned;

struct State {
    value: u32,
    pinned: PhantomPinned,
}

trait WholeReference {}
impl WholeReference for &State {}

fn require_unpin<T: Unpin>() {}

fn require_whole<T: WholeReference>() {}

fn main() {
    // The reference rule must not make the referent Unpin.
    require_unpin::<State>(); //~ ERROR `PhantomPinned` cannot be unpinned
    // Nor may it discard views when matching arbitrary reference impls.
    require_whole::<&{value} State>(); //~ ERROR the trait bound
}
