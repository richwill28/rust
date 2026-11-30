//@ check-fail
//@ edition: 2021

#![allow(dead_code)]

#[derive(Clone, Copy)]
struct Inner {
    x: i32,
    y: i32,
}

struct Outer {
    inner: Inner,
}

impl Inner {
    fn read_y(&{y} self) -> i32 {
        self.y
    }

    fn write_x(&mut {mut x} self) {
        self.x += 1;
    }

    fn read_whole(&self) -> i32 {
        self.x + self.y
    }

    fn take(self) -> Self {
        self
    }
}

impl Outer {
    fn sibling(&{inner.x} self) -> i32 {
        self.inner.read_y() //~ ERROR access is not permitted by reference type
    }

    fn stronger_permission(&mut {inner.x, mut inner.y} self) {
        self.inner.write_x(); //~ ERROR access is not permitted by reference type
    }

    fn whole_receiver(&{inner.x} self) -> i32 {
        self.inner.read_whole() //~ ERROR access is not permitted by reference type
    }

    fn by_value(&{inner.x} self) -> Inner {
        self.inner.take() //~ ERROR access is not permitted by reference type
    }

    fn qualified(&{inner.x} self) -> i32 {
        Inner::read_y(&self.inner) //~ ERROR access is not permitted by reference type
    }
}

fn main() {}
