//@ revisions: disjoint conflict
//@[disjoint] check-pass

#![feature(negative_impls, with_negative_coherence, rustc_attrs)]
#![allow(internal_features, dead_code)]

struct State {
    a: u32,
    b: u32,
}

trait Bad {}
impl !Bad for u32 {}

struct Other;

impl !Bad for &str {}
impl !Bad for &Other {}

#[rustc_strict_coherence]
trait Outer {}
// The negative impl for u32 proves this pair is disjoint regardless of the receiver views.
impl<T: Bad> Outer for (&{a} State, T) {}
impl Outer for (&{b} State, u32) {}

#[rustc_strict_coherence]
trait StrCase {}
impl<T: Bad> StrCase for (&{a} State, T) {}
impl StrCase for (&{b} State, &str) {}
impl StrCase for (&{b} State, &Other) {}

#[cfg(conflict)]
trait Polarity {}
#[cfg(conflict)]
impl Polarity for &{a} State {}
#[cfg(conflict)]
impl !Polarity for &{b} State {} //[conflict]~ ERROR E0751

#[cfg(conflict)]
mod view_guard {
    use super::State;

    trait Bound {}
    impl !Bound for &{a} State {}

    #[rustc_strict_coherence]
    trait Checked {}
    // A negative impl for the first view does not prove the bound false for the second.
    impl<T: Bound> Checked for (T, &{a} State) {}
    impl Checked for (&{b} State, &{b} State) {} //[conflict]~ ERROR E0119
}

#[cfg(conflict)]
mod repeated {
    use super::State;

    trait Bound {}
    impl !Bound for &{a} State {}

    // Unifying the repeated T must give the same answer in either tuple order.
    #[rustc_strict_coherence]
    trait LeftFirst {}
    impl<T: Bound> LeftFirst for (T, T) {}
    impl LeftFirst for (&{a} State, &{b} State) {} //[conflict]~ ERROR E0119

    #[rustc_strict_coherence]
    trait RightFirst {}
    impl<T: Bound> RightFirst for (T, T) {}
    impl RightFirst for (&{b} State, &{a} State) {} //[conflict]~ ERROR E0119
}

#[cfg(conflict)]
mod projected {
    use super::State;

    trait Source {
        type Out;
    }

    impl Source for u8 {
        type Out = &'static {a} State;
    }

    impl Source for u16 {
        type Out = &'static {b} State;
    }

    trait Bound {}
    impl !Bound for &{a} State {}

    #[rustc_strict_coherence]
    trait LeftFirst {}
    impl<T: Bound> LeftFirst for (T, T) {}
    impl LeftFirst for (<u8 as Source>::Out, <u16 as Source>::Out) {} //[conflict]~ ERROR E0119

    #[rustc_strict_coherence]
    trait RightFirst {}
    impl<T: Bound> RightFirst for (T, T) {}
    impl RightFirst for (<u16 as Source>::Out, <u8 as Source>::Out) {} //[conflict]~ ERROR E0119
}

fn main() {}
