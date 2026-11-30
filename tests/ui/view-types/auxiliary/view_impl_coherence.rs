pub struct State {
    pub a: u32,
    pub b: u32,
}

pub trait Upstream<T> {}

impl<T> Upstream<T> for &State {}
