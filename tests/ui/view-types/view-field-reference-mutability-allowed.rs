//@ check-pass

#![crate_type = "lib"]

pub struct Fields<'a> {
    pub shared: &'a i32,
    pub exclusive: &'a mut i32,
}

pub fn replace_shared<'a>(fields: &mut {mut shared} Fields<'a>, new: &'a i32) -> i32 {
    fields.shared = new;
    *fields.shared
}

pub fn reborrow_exclusive<'s>(fields: &'s mut {mut exclusive} Fields<'_>) -> &'s mut i32 {
    &mut *fields.exclusive
}

pub struct Nested<'a> {
    pub inner: Fields<'a>,
}

pub fn update_nested(nested: &mut {mut inner.exclusive} Nested<'_>) {
    *nested.inner.exclusive += 1;
}
