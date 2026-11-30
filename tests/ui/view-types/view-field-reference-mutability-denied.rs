//@ check-fail

#![crate_type = "lib"]

pub struct Fields<'a> {
    pub shared: &'a i32,
    pub slice: &'a [i32],
}

pub fn write(fields: &mut {mut shared} Fields<'_>) {
    *fields.shared = 1; //~ ERROR cannot assign
}

pub fn reborrow(fields: &mut {mut shared} Fields<'_>) {
    let _ = &mut *fields.shared; //~ ERROR cannot borrow
}

pub fn write_element(fields: &mut {mut slice} Fields<'_>) {
    fields.slice[0] = 1; //~ ERROR cannot assign
}
