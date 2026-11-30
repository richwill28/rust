//@ run-pass
//@ edition: 2021
//@ revisions: current next
//@[next] compile-flags: -Znext-solver
//@ compile-flags: -Zvalidate-mir

struct Entry {
    id: u32,
    other: u32,
}

impl Entry {
    fn id(&{id} self) -> &u32 {
        &self.id
    }

    fn bump(&mut {mut id} self) {
        self.id += 1;
    }
}

trait Source {
    type Input;
}

impl<T> Source for Option<T> {
    type Input = T;
}

fn apply<S: Source, F, R>(_: &S, f: F, value: S::Input) -> R
where
    F: FnOnce(S::Input) -> R,
{
    assert_eq!(std::mem::size_of::<F>(), 0);
    f(value)
}

fn sum<'a>(values: impl Iterator<Item = &'a Entry>) -> u32 {
    values.map(Entry::id).sum()
}

fn main() {
    let mut e = Entry { id: 5, other: 11 };
    std::iter::once(&mut e).for_each(Entry::bump);
    assert_eq!(sum(std::iter::once(&e)), 6);
    assert_eq!(apply(&Some(&e), Entry::id, &e), &6);

    let part: &{id} Entry = &e;
    assert_eq!(apply(&Some(part), Entry::id, part), &6);
    assert_eq!(e.other, 11);
}
