//@ revisions: enabled disabled
//@ compile-flags: -Copt-level=3 -Cno-prepopulate-passes
//@[enabled] compile-flags: -Zmutable-noalias=yes
//@[disabled] compile-flags: -Zmutable-noalias=no

#![crate_type = "lib"]

use std::cell::Cell;
use std::marker::PhantomPinned;

pub struct Inner<T> {
    pub value: T,
    pub cell: Cell<u32>,
}

pub struct State<T> {
    pub count: u32,
    pub inner: Inner<T>,
}

// A mutable view can be noalias even if an omitted field is a Cell. The view
// supplies no whole-struct dereferenceability guarantee in either revision.
// enabled-DAG: @exclusive_field(ptr noalias noundef nonnull align {{[0-9]+}} %_1)
// disabled-DAG: @exclusive_field(ptr noundef nonnull align {{[0-9]+}} %_1)
#[no_mangle]
pub fn exclusive_field(_: &mut {mut count} State<u32>) {}

// Interior mutability is compatible with exclusive access to the cell itself.
// enabled-DAG: @exclusive_cell(ptr noalias noundef nonnull align {{[0-9]+}} %_1)
// disabled-DAG: @exclusive_cell(ptr noundef nonnull align {{[0-9]+}} %_1)
#[no_mangle]
pub fn exclusive_cell(_: &mut {mut inner.cell} State<u32>) {}

// Check the selected nested field's instantiated type. Its containing struct
// has interior mutability in both cases.
// enabled-DAG: @mixed_frozen(ptr noalias noundef nonnull align {{[0-9]+}} %_1)
// disabled-DAG: @mixed_frozen(ptr noundef nonnull align {{[0-9]+}} %_1)
#[no_mangle]
pub fn mixed_frozen(_: &mut {mut count, inner.value} State<u32>) {}

// CHECK-DAG: @mixed_cell(ptr noundef nonnull align {{[0-9]+}} %_1)
#[no_mangle]
pub fn mixed_cell(_: &mut {mut count, inner.value} State<Cell<u32>>) {}

// CHECK-DAG: @shared_frozen(ptr noalias noundef nonnull readonly align {{[0-9]+}} %_1)
#[no_mangle]
pub fn shared_frozen(_: &{inner.value} State<u32>) {}

// CHECK-DAG: @shared_cell(ptr noundef nonnull align {{[0-9]+}} %_1)
#[no_mangle]
pub fn shared_cell(_: &{inner.value} State<Cell<u32>>) {}

// CHECK-DAG: @pinned(ptr noundef nonnull align {{[0-9]+}} %_1)
#[no_mangle]
pub fn pinned(_: &mut {mut inner} State<PhantomPinned>) {}

pub struct Movable {
    pub inner: Inner<PhantomPinned>,
    pub count: u32,
}

impl Unpin for Movable {}

// A manual Unpin impl for the outer struct does not make its field Unpin.
// CHECK-DAG: @pinned_field(ptr noundef nonnull align {{[0-9]+}} %_1)
#[no_mangle]
pub fn pinned_field(_: &mut {mut inner} Movable) {}

// Argument noalias and readonly must not appear on the return value.
// CHECK-DAG: define noundef nonnull align {{[0-9]+}} ptr @return_view(ptr noalias noundef nonnull readonly align {{[0-9]+}} %x)
#[no_mangle]
pub fn return_view(x: &{inner.value} State<u32>) -> &{inner.value} State<u32> {
    x
}
