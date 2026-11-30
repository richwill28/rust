//@ run-pass
//@ edition: 2021
//@ revisions: erased retained
//@[erased] compile-flags: -O -Zvalidate-mir
//@[retained] compile-flags: -O -Zvalidate-mir -Zmir-enable-passes=-EraseViews

#![allow(dead_code)]

// Keep the calls out of line to exercise argument passing with and without view erasure.
struct S {
    a: u32,
    b: u32,
}

#[inline(never)]
fn direct(p: &{a} S) -> u32 {
    p.a
}

#[inline(never)]
fn pair(p: (&{a} S, u32)) -> u32 {
    p.0.a + p.1
}

// EraseViews runs before T is instantiated. Only the first tuple element loses its view.
#[inline(never)]
fn generic_pair<T>(p: (&{a} S, T)) -> (u32, T) {
    (p.0.a, p.1)
}

#[inline(never)]
fn indirect(p: (&{a} S, u64, u64, u64, u64)) -> u32 {
    p.0.a + p.1 as u32
}

#[inline(never)]
fn nested(p: &&{a} S) -> u32 {
    (**p).a
}

#[inline(never)]
fn returned(p: &{a} S) -> &{a} S {
    p
}

struct Stored<'a> {
    p: &'a {a} S,
}

#[inline(never)]
fn stored(p: Stored<'_>) -> u32 {
    p.p.a
}

#[inline(never)]
fn invoke(f: fn(&{a} S) -> u32, p: &{a} S) -> u32 {
    f(p)
}

fn main() {
    let s = std::hint::black_box(S { a: 7, b: 11 });
    assert_eq!(direct(&s), 7);
    assert_eq!(pair((&s, 3)), 10);
    let b: &{b} S = &s;
    let (a, b) = generic_pair((&s, b));
    assert_eq!((a, b.b), (7, 11));
    assert_eq!(indirect((&s, 4, 0, 0, 0)), 11);
    let p: &{a} S = &s;
    assert_eq!(nested(&p), 7);
    assert_eq!(returned(&s).a, 7);
    assert_eq!(stored(Stored { p: &s }), 7);
    assert_eq!(invoke(std::hint::black_box(direct), &s), 7);
    let captured = || direct(&s);
    assert_eq!(captured(), 7);
}
