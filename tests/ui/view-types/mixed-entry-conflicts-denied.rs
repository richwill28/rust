//@ check-fail
//@ edition: 2021
//@ revisions: nll polonius next
//@[polonius] compile-flags: -Zpolonius=legacy
//@[next] compile-flags: -Zpolonius=next

#![allow(dead_code)]

struct S {
    a: i32,
    b: i32,
}

fn mixed(s: &mut {b, mut a} S) -> &mut i32 {
    &mut s.a
}

fn write_shared(s: &mut S) {
    let a = mixed(s);
    s.b += 1; //~ ERROR cannot assign
    *a += 1;
}

fn borrow_shared_mutably(s: &mut S) {
    let a = mixed(s);
    let b = &mut s.b;
    //~^ ERROR cannot borrow `s.b` as mutable because it is also borrowed as immutable
    *a += *b;
}

fn read_mutable(s: &mut S) {
    let a = mixed(s);
    let other = s.a; //~ ERROR cannot use
    *a += other;
}

fn whole_parent(s: &mut S) {
    let a = mixed(s);
    let all = &*s; //~ ERROR cannot borrow
    *a += all.b;
}

struct Nested {
    inner: S,
    other: i32,
}

fn nested<'a>(s: &'a mut {inner.b, mut inner.a} Nested) -> &'a mut i32 {
    &mut s.inner.a
}

fn nested_parent(s: &mut Nested) {
    let a = nested(s);
    let all = &s.inner; //~ ERROR cannot borrow
    *a += all.b;
}

fn main() {}
