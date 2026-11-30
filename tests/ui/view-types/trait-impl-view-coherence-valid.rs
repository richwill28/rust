//@ edition: 2021
//@ run-pass

#![allow(dead_code)]

struct State {
    a: u32,
    b: u32,
}

struct Other {
    a: u32,
    b: u32,
}

trait Tag<T> {
    const VALUE: u8;
}

impl Tag<u8> for &{a, b} State {
    const VALUE: u8 = 1;
}

impl Tag<u8> for &mut {mut a} State {
    const VALUE: u8 = 2;
}

impl Tag<u8> for &{a} Other {
    const VALUE: u8 = 3;
}

impl Tag<u16> for &{a} State {
    const VALUE: u8 = 4;
}

struct Wrapper<T>(T);

trait Project {
    type Out;
}

impl Project for u32 {
    type Out = u32;
}

trait Guarded {
    const VALUE: u8;
}

impl<T: Project<Out = &'static {a} State>> Guarded for Wrapper<T> {
    const VALUE: u8 = 5;
}

impl Guarded for Wrapper<u32> {
    const VALUE: u8 = 6;
}

impl Wrapper<&{a} State> {
    fn entry() -> u8 {
        7
    }
}

impl Wrapper<&{b} State> {
    fn entry() -> u8 {
        8
    }
}

fn main() {
    assert_eq!(<&{b, a} State as Tag<u8>>::VALUE, 1);
    assert_eq!(<&mut {mut a} State as Tag<u8>>::VALUE, 2);
    assert_eq!(<&{a} Other as Tag<u8>>::VALUE, 3);
    assert_eq!(<&{a} State as Tag<u16>>::VALUE, 4);
    assert_eq!(<Wrapper<u32> as Guarded>::VALUE, 6);
    assert_eq!(Wrapper::<&{a} State>::entry(), 7);
    assert_eq!(Wrapper::<&{b} State>::entry(), 8);
}
