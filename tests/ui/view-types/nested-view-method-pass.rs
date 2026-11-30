//@ run-pass
//@ edition: 2021

struct Inner {
    x: i32,
    y: i32,
}

struct Outer {
    inner: Inner,
}

struct Root {
    outer: Outer,
}

impl Inner {
    fn read_x(&{x} self) -> i32 {
        self.x
    }

    fn add_x(&mut {mut x} self, n: i32) {
        self.x += n;
    }
}

impl Outer {
    fn read(&{inner.x} self) -> i32 {
        self.inner.read_x()
    }

    fn update(&mut {mut inner.x} self) {
        self.inner.add_x(self.inner.read_x());
        Inner::add_x(&mut self.inner, 3);
    }
}

impl Root {
    fn read(&{outer.inner.x} self) -> i32 {
        self.outer.inner.read_x()
    }
}

fn main() {
    let mut s = Root { outer: Outer { inner: Inner { x: 4, y: 1 } } };
    let y = &mut s.outer.inner.y;
    assert_eq!(s.outer.read(), 4);
    s.outer.update();
    assert_eq!(s.read(), 11);
    *y += 1;
    assert_eq!(*y, 2);
}
