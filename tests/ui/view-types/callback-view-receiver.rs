//@ run-pass
//@ edition: 2021
//@ revisions: current next retained
//@[next] compile-flags: -Znext-solver
//@[retained] compile-flags: -Zmir-enable-passes=-EraseViews
//@ compile-flags: -Zvalidate-mir

struct Entry {
    id: i32,
    other: i32,
}

impl Entry {
    fn plain_id(&self) -> i32 {
        self.id
    }

    fn other(&{other} self) -> i32 {
        self.other
    }

    fn id(&{id} self) -> i32 {
        self.id
    }

    fn id_again(&{id} self) -> i32 {
        self.id + 1
    }

    fn get(&{id} self) -> &i32 {
        &self.id
    }

    fn set(&mut {mut id} self, value: i32) {
        self.id = value;
    }

    fn bump(&mut {mut id} self) {
        self.id += 1;
    }
}

const ID: fn(&Entry) -> i32 = Entry::id;

fn apply<F: for<'a> Fn(&'a Entry) -> &'a i32>(f: F, value: &Entry) -> &i32 {
    assert_eq!(std::mem::size_of::<F>(), 0);
    f(value)
}

fn update<F: FnMut(&mut Entry, i32)>(mut f: F, value: &mut Entry) {
    assert_eq!(std::mem::size_of::<F>(), 0);
    f(value, 10);
    f(value, 11);
}

fn main() {
    let mut entry = Entry { id: 7, other: 3 };
    assert_eq!(Some(&entry).map(Entry::id), Some(7));
    assert_eq!(Some(&entry).map(Entry::get), Some(&7));

    // Iterator::map expects the iterator's associated Item type as its callback input.
    let entries = [&entry, &entry];
    let plain = entries.into_iter().map(Entry::plain_id);
    let viewed = entries.into_iter().map(Entry::id);
    assert_eq!(std::mem::size_of_val(&viewed), std::mem::size_of_val(&plain));
    assert!(viewed.eq(plain));

    let which = std::hint::black_box(true);
    let left = if which { Entry::id } else { Entry::plain_id };
    let right = if which { Entry::plain_id } else { Entry::id };
    assert_eq!((left(&entry), right(&entry)), (7, 7));
    for choices in [[Entry::id, Entry::other], [Entry::other, Entry::id]] {
        assert_eq!(choices.iter().map(|f| f(&entry)).sum::<i32>(), 10);
    }

    // The first two methods already form a pointer with a view when the third item arrives.
    let choices = [Entry::id, Entry::id_again, Entry::plain_id];
    assert_eq!(choices.map(|f| f(&entry)), [7, 8, 7]);
    let matched = match std::hint::black_box(1) {
        0 => Entry::id,
        2 => panic!("unexpected choice"),
        1 => Entry::id_again,
        _ => Entry::plain_id,
    };
    assert_eq!(matched(&entry), 8);
    let with_closure = if which { Entry::id } else { |e: &Entry| e.other };
    assert_eq!(with_closure(&entry), 7);

    let exact: &{id} Entry = &entry;
    assert_eq!([exact, exact].into_iter().map(Entry::id).sum::<i32>(), 14);

    assert_eq!(*apply(Entry::get, &entry), 7);
    let get = Entry::id;
    assert_eq!(Some(&entry).map(get), Some(7));
    assert_eq!(ID(&entry), 7);
    let dynamic: &dyn Fn(&Entry) -> i32 = &Entry::id;
    assert_eq!(dynamic(&entry), 7);
    let boxed: Box<dyn FnOnce(&Entry) -> i32> = Box::new(Entry::id);
    assert_eq!(boxed(&entry), 7);

    // An exact view signature can still call the method with its original permissions.
    let only_id: fn(&{id} Entry) -> i32 = Entry::id;
    let other = &mut entry.other;
    assert_eq!(only_id(&entry), 7);
    *other += 1;

    Some(&mut entry).map(Entry::bump);
    assert_eq!(entry.id, 8);
    update(Entry::set, &mut entry);
    assert_eq!(entry.id, 11);
    assert_eq!(entry.other, 4);
}
