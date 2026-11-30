//@ add-minicore
//@ revisions: aarch64 x86_64
//@ [aarch64] compile-flags: --target aarch64-unknown-none
//@ [aarch64] needs-llvm-components: aarch64
//@ [x86_64] compile-flags: --target x86_64-unknown-none
//@ [x86_64] needs-llvm-components: x86
//@ compile-flags: -Cno-prepopulate-passes -Copt-level=0 -Zsanitizer=kcfi

#![feature(no_core, lang_items)]
#![crate_type = "lib"]
#![no_core]

extern crate minicore;

// Both parameters of the callback are ordinary mutable references. The method
// has a view on the first, so an indirect call can require a different KCFI tag.
pub struct State {
    pub a: u32,
    pub b: u32,
}

impl State {
    #[no_mangle]
    pub fn update(&mut {mut a} self, other: &mut State) {
        self.a = other.b;
    }
}

type Callback = fn(&mut State, &mut State);

// CHECK: @CALLBACK = {{.*}}ptr @[[ADAPTER:[^, ]+]]
// CHECK-DAG: define {{.*}}@[[ADAPTER]]({{.*}}!{{<unknown kind #36>|kcfi_type}} ![[META:[0-9]+]]
// CHECK-DAG: ret ptr @[[ADAPTER]]
// CHECK-DAG: [ "kcfi"(i32 [[TAG:-?[0-9]+]]) ]
// CHECK: ![[META]] = !{i32 [[TAG]]}

#[no_mangle]
pub static mut CALLBACK: Callback = State::update;

#[no_mangle]
pub fn adapted() -> Callback {
    State::update
}

#[no_mangle]
pub fn invoke(f: Callback, x: &mut State, y: &mut State) {
    f(x, y);
}
