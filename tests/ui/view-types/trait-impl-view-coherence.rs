//@ edition: 2021
//@ aux-build: view_impl_coherence.rs

#![allow(dead_code)]

extern crate view_impl_coherence;
use view_impl_coherence::{State, Upstream};

trait Whole {}
impl Whole for &State {}
impl Whole for &{a} State {} //~ ERROR E0119

trait Fields {}
impl Fields for &{a} State {}
impl Fields for &{b} State {} //~ ERROR E0119

trait Permission {}
impl Permission for &mut {a} State {}
impl Permission for &mut {mut a} State {} //~ ERROR E0119

struct Wrapper<T>(T);

trait Nested {}
impl Nested for Wrapper<&{a} State> {}
impl Nested for Wrapper<&{b} State> {} //~ ERROR E0119

trait Argument<T> {}
impl Argument<&{a} State> for () {}
impl Argument<&{b} State> for () {} //~ ERROR E0119

trait Callback {}
impl Callback for for<'a> fn(&'a {a} State) {}
impl Callback for for<'b> fn(&'b {b} State) {} //~ ERROR E0119

trait Project {
    type Out;
}

struct Left;

struct Right;

impl Project for Left {
    type Out = &'static {a} State;
}

impl Project for Right {
    type Out = &'static {b} State;
}

trait Projected {}
impl Projected for <Left as Project>::Out {}
impl Projected for <Right as Project>::Out {} //~ ERROR E0119

trait Repeat {}
impl<T> Repeat for (T, T) {}
impl Repeat for (&{a} State, &{b} State) {} //~ ERROR E0119

trait ByProjection {}
impl<T: Project<Out = &'static {a} State>> ByProjection for Wrapper<T> {}
impl ByProjection for Wrapper<Right> {} //~ ERROR E0119

trait Marker {}
impl Marker for &{a} State {}

trait ByMarker {}
impl<T: Marker> ByMarker for T {}
impl ByMarker for &{b} State {} //~ ERROR E0119

// The local trait argument makes this impl legal under the orphan rules.
struct Local;

impl Upstream<Local> for &{a} State {} //~ ERROR E0119

fn main() {}
