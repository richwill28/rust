//@ edition: 2021

#![allow(dead_code, unused_variables)]

fn abstract_parameter<T>(x: &{a} T) {}
//~^ ERROR only reference types to structs can be enriched with a view

fn abstract_return<T>(x: &T) -> &{a} T {
    //~^ ERROR only reference types to structs can be enriched with a view
    panic!()
}

type Identity<T> = T;

fn abstract_alias<T>(x: &{a} Identity<T>) {}
//~^ ERROR only reference types to structs can be enriched with a view

trait AbstractSelf {
    fn inspect(x: &{a} Self) {}
    //~^ ERROR only reference types to structs can be enriched with a view
}

trait Associated {
    type Value;
}

fn associated<T: Associated>(x: &{a} T::Value) {}
//~^ ERROR only reference types to structs can be enriched with a view

fn main() {}
