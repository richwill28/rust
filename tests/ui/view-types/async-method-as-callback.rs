//@ run-pass
//@ edition: 2024
//@ revisions: current next
//@[next] compile-flags: -Znext-solver

use std::future::{Future, poll_fn};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

struct S {
    value: u32,
    spare: u32,
}

impl S {
    async fn read(&{value} self) -> &u32 {
        let mut first_poll = true;
        poll_fn(|cx| {
            if std::mem::take(&mut first_poll) {
                cx.waker().wake_by_ref();
                Poll::Pending
            } else {
                Poll::Ready(())
            }
        })
        .await;
        &self.value
    }

    async fn add(&mut {mut value} self, n: u32) -> u32 {
        self.value += n;
        self.value
    }
}

async fn read<F: for<'a> AsyncFn(&'a S) -> &'a u32>(f: F, s: &S) -> &u32 {
    assert_eq!(std::mem::size_of::<F>(), 0);
    f(s).await
}

async fn add<F: AsyncFnMut(&mut S, u32) -> u32>(mut f: F, s: &mut S) -> u32 {
    f(s, 5).await
}

async fn once<F: AsyncFnOnce(&mut S, u32) -> u32>(f: F, s: &mut S) -> u32 {
    f(s, 2).await
}

fn main() {
    let fut = async {
        let mut s = S { value: 3, spare: 42 };
        assert_eq!(*read(S::read, &s).await, 3);
        assert_eq!(add(S::add, &mut s).await, 8);
        assert_eq!(once(S::add, &mut s).await, 10);
        assert_eq!(s.spare, 42);
    };
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    assert_eq!(fut.as_mut().poll(&mut cx), Poll::Pending);
    assert_eq!(fut.as_mut().poll(&mut cx), Poll::Ready(()));
}
