//@ run-pass
//@ edition: 2021

struct Pair<T> {
    value: T,
    other: T,
}

impl<T> Pair<T> {
    fn set<U: Into<T>>(&mut {mut value} self, new: U) {
        self.value = new.into();
    }

    fn get(&{value} self) -> &T {
        &self.value
    }
}

fn main() {
    let mut pair = Box::new(Pair { value: 0u32, other: 42 });
    let other = &mut pair.other;
    pair.set::<u16>(7);
    assert_eq!(*pair.get(), 7);
    assert_eq!(*other, 42);
}
