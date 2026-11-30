//@ check-pass
//@ edition: 2021
//@ revisions: nll polonius next
//@[polonius] compile-flags: -Zpolonius=legacy
//@[next] compile-flags: -Zpolonius=next

#![allow(dead_code)]

struct S {
    a: i32,
    b: i32,
    other: i32,
}

impl S {
    fn mixed(&mut {mut a, b} self) -> &mut i32 {
        &mut self.a
    }
}

// The shared borrow of `b` is valid on either side of the call to `mixed`.
fn before(s: &mut S) {
    let b = &s.b;
    let a = s.mixed();
    *a += *b;
}

fn after(s: &mut S) {
    let a = s.mixed();
    let b = &s.b;
    *a += *b;
}

fn read_after(s: &mut S) {
    let a = s.mixed();
    *a += s.b;
}

fn free(s: &mut {mut a, b} S) -> &mut i32 {
    &mut s.a
}

fn free_after(s: &mut S) {
    let a = free(s);
    let b = &s.b;
    *a += *b;
}

fn explicit(s: &mut S) {
    let r: &mut {mut a, b} S = &mut *s;
    let b = &s.b;
    r.a += *b;
}

fn all_shared(s: &mut S) {
    let r: &mut {a, b} S = &mut *s;
    let a = &s.a;
    let b = &s.b;
    let _ = r.a + r.b + *a + *b;
}

struct Nested {
    inner: S,
    other: i32,
}

fn nested<'a>(s: &'a mut {inner.b, mut inner.a} Nested) -> &'a mut i32 {
    &mut s.inner.a
}

fn nested_after(s: &mut Nested) {
    let a = nested(s);
    let b = &s.inner.b;
    *a += *b;
}

fn main() {}
