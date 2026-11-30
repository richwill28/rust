//@ run-pass
//@ edition: 2021

#![allow(dead_code)]

struct Inner {
    x: i32,
    y: i32,
}

struct S {
    a: i32,
    b: i32,
    inner: Inner,
    tail: i32,
}

fn write_a(s: &mut {mut a} S) {
    s.a += 1;
}

fn read_b(s: &{b} S) -> i32 {
    s.b
}

fn read_all(s: &S) -> i32 {
    s.a + s.b
}

fn write_x(s: &mut {mut x} Inner) {
    s.x += 1;
}

fn read_inner(s: &{inner} S) -> i32 {
    s.inner.x + s.inner.y
}

fn main() {
    let mut s = S { a: 0, b: 2, inner: Inner { x: 0, y: 3 }, tail: 4 };
    let tail = &s.tail;

    let mut forward = || {
        write_a(&mut s);
        read_b(&s)
    };
    assert_eq!(forward(), 2);
    assert_eq!(*tail, 4);

    let mut reverse = || {
        let b = read_b(&s);
        write_a(&mut s);
        b
    };
    assert_eq!(reverse(), 2);
    assert_eq!(*tail, 4);

    // Capturing `s` puts the write to `s.inner.x` in the same view as the read of `s.b`.
    let mut nested_forward = || {
        write_x(&mut s.inner);
        read_b(&s)
    };
    assert_eq!(nested_forward(), 2);
    assert_eq!(*tail, 4);

    let mut nested_reverse = || {
        let b = read_b(&s);
        write_x(&mut s.inner);
        b
    };
    assert_eq!(nested_reverse(), 2);
    assert_eq!(*tail, 4);

    // Reading `inner` and writing `inner.x` requires one mutable entry for `inner`.
    let mut overlap = || {
        write_x(&mut s.inner);
        read_inner(&s)
    };
    assert_eq!(overlap(), 6);
    assert_eq!(*tail, 4);

    // `read_all` needs all of `s`, even though `write_a` borrows only `a`.
    let mut full = || {
        write_a(&mut s);
        read_all(&s)
    };
    assert_eq!(full(), 5);
    assert_eq!(s.a, 3);
}
