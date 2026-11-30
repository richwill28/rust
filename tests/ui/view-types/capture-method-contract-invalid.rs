//@ check-fail
//@ edition: 2021

#![allow(dead_code)]

struct S {
    a: i32,
    b: i32,
}

impl S {
    fn write_a(&mut {mut a} self) {
        self.a += 1;
    }

    fn read_b(&{b} self) -> i32 {
        self.b
    }
}

fn main() {
    let mut s = S { a: 0, b: 1 };
    let rb = &mut s.b;
    let mut f = || {
        //~^ ERROR cannot borrow
        s.write_a();
        s.read_b()
    };
    let x = f();
    *rb += x;
}
