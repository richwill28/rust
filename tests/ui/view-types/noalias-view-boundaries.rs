//@ edition: 2021
//@ run-pass
//@ revisions: unoptimized optimized no_erasure
//@[unoptimized] compile-flags: -Copt-level=0
//@[optimized] compile-flags: -Copt-level=3
//@[no_erasure] compile-flags: -Copt-level=3 -Zmir-enable-passes=-EraseViews

#![allow(dead_code)]

use std::cell::Cell;

#[repr(C)]
pub struct State {
    pub x: u32,
    pub cell: Cell<u32>,
}

type Probe = fn(&mut {mut x, cell} State, &Cell<u32>) -> u32;

#[inline(never)]
#[no_mangle]
pub fn view_probe(p: &mut {mut x, cell} State, q: &Cell<u32>) -> u32 {
    let before = p.cell.get();
    q.set(before + 1);
    p.x += 1;
    p.cell.get()
}

#[inline(never)]
#[no_mangle]
pub fn view_indirect(f: Probe, p: &mut {mut x, cell} State, q: &Cell<u32>) -> u32 {
    f(p, q)
}

pub struct Holder<'a> {
    p: &'a mut {mut x, cell} State,
}

#[inline(never)]
#[no_mangle]
pub fn view_stored(h: Holder<'_>, q: &Cell<u32>) -> u32 {
    view_probe(h.p, q)
}

#[inline(never)]
fn invoke<F: FnOnce() -> u32>(f: F) -> u32 {
    f()
}

#[inline(never)]
#[no_mangle]
pub fn view_captured(p: &mut {mut x, cell} State, q: &Cell<u32>) -> u32 {
    invoke(|| view_probe(p, q))
}

#[inline(always)]
fn inline_probe(p: &mut {mut x, cell} State, q: &Cell<u32>) -> u32 {
    let before = p.cell.get();
    q.set(before + 1);
    p.x += 1;
    p.cell.get()
}

#[inline(never)]
#[no_mangle]
pub fn view_inlined(p: &mut {mut x, cell} State, q: &Cell<u32>) -> u32 {
    inline_probe(p, q)
}

#[inline(never)]
#[no_mangle]
pub fn ordinary_mut(p: &mut u32) -> u32 {
    *p += 1;
    *p
}

#[inline(never)]
#[no_mangle]
pub fn ordinary_shared(p: &u32) -> u32 {
    *p
}

fn main() {
    for mode in 0..5 {
        let mut s = State { x: 0, cell: Cell::new(10) };
        let q = &s.cell;
        let result = match mode {
            0 => view_probe(&mut s, q),
            1 => view_indirect(std::hint::black_box(view_probe as Probe), &mut s, q),
            2 => view_stored(Holder { p: &mut s }, q),
            3 => view_captured(&mut s, q),
            _ => view_inlined(&mut s, q),
        };
        assert_eq!(result, 11);
        assert_eq!(s.cell.get(), 11);
        assert_eq!(s.x, 1);
    }
}
