use std::any::TypeId;

pub struct S {
    pub a: u32,
    pub b: u32,
}

#[inline(never)]
pub fn generic<T: 'static>() -> TypeId {
    TypeId::of::<T>()
}

#[inline(never)]
pub fn from_auxiliary() -> [TypeId; 2] {
    [generic::<&S>(), generic::<&{a} S>()]
}
