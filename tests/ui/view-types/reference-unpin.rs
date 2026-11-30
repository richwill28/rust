//@ check-pass
//@ revisions: current next
//@[next] compile-flags: -Znext-solver

#![allow(dead_code)]

use std::marker::PhantomPinned;

struct State<T: ?Sized> {
    pinned: PhantomPinned,
    value: T,
}

impl<T> State<T> {
    fn read(&{value} self) -> &T {
        &self.value
    }

    fn touch(&mut {mut value} self) {
        let _ = &mut self.value;
    }
}

fn require_unpin<T: Unpin + ?Sized>() {}

fn check_unpin<T: Unpin>(_: &T) {}

fn references<T: ?Sized>() {
    require_unpin::<&State<T>>();
    require_unpin::<&mut State<T>>();
    require_unpin::<&{value} State<T>>();
    require_unpin::<&mut {mut value} State<T>>();
    require_unpin::<&{pinned, value} State<T>>();
    require_unpin::<&mut {pinned, mut value} State<T>>();
    require_unpin::<(&{value} State<T>, &mut {mut value} State<T>)>();
}

fn main() {
    references::<PhantomPinned>();
    references::<[u8]>();
    let mut state = State { pinned: PhantomPinned, value: 1u32 };
    let iter = [0].iter().filter_map(|_| Some(state.read())).map(|x| *x);
    check_unpin(&iter);
    let closure = || state.touch();
    check_unpin(&closure);
}
