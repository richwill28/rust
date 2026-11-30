//@ check-pass
//@ edition: 2021

#![allow(dead_code)]

use std::cell::Cell;

#[derive(Copy, Clone)]
struct S {
    a: i32,
    b: i32,
}

impl S {
    fn get_a(&{a} self) -> i32 {
        self.a
    }

    fn narrow(&{a, b} self) -> i32 {
        self.get_a()
    }
}

fn identity(s: &{a} S) -> &{a} S {
    s
}

fn selected(s: &{a} S) -> i32 {
    (*s).a + identity(s).a
}

fn closure_selected(s: &{a} S) -> i32 {
    let read = || (*s).a;
    read()
}

// Copying `*s` reads every field. Assigning to `*s` writes every field.
fn whole_copy(s: &{a, b} S) -> S {
    *s
}

fn whole_assignment(s: &mut {mut a, mut b} S) {
    *s = S { a: 1, b: 2 };
    let _ = std::mem::replace(s, S { a: 3, b: 4 });
}

fn selected_pattern(s: &{a} S) -> i32 {
    let S { a, .. } = s;
    *a
}

struct Nested {
    inner: S,
    other: i32,
}

fn nested_read(s: &{inner.a} Nested) -> i32 {
    (*s).inner.a
}

fn containing_prefix(s: &{inner} Nested) -> i32 {
    (*s).inner.b
}

fn nested_write(s: &mut {mut inner.a} Nested) {
    (*s).inner.a += 1;
}

struct Interior {
    number: i32,
    cell: Cell<i32>,
}

fn interior(s: &mut {mut number, cell} Interior) {
    s.cell.set(1);
    s.number += 1;
}

struct Pointer {
    pointer: *mut i32,
    other: i32,
}

unsafe fn raw_target(s: &{pointer} Pointer) {
    unsafe {
        *s.pointer = 1;
    }
}

fn mixed_read(s: &mut {mut a, b} S) -> i32 {
    s.a += 1;
    s.b
}

fn closure_implicit_view(s: &mut {mut a, b} S) -> i32 {
    let mut read = || mixed_read(s);
    read()
}

fn closure_explicit_view(s: &mut {mut a, b} S) -> i32 {
    let mut read = || {
        let r: &mut {mut a, b} S = &mut *s;
        mixed_read(r)
    };
    read()
}

fn closure_explicit_shared_view(s: &{a} S) -> i32 {
    let read = || {
        let r: &{a} S = &*s;
        r.a
    };
    read()
}

fn main() {}
