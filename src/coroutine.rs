//! Cooperative coroutines driven once per frame.
//!
//! ```no_run
//! use cici::*;
//!
//! cici::run(|| {
//!     cici::coroutine::start(async {
//!         println!("frame 1");
//!         cici::coroutine::next_frame().await;
//!         println!("frame 2");
//!     });
//! });
//! ```

use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

type Task = Pin<Box<dyn Future<Output = ()>>>;

thread_local! {
    static TASKS: RefCell<Vec<Task>> = const { RefCell::new(Vec::new()) };
}

struct NoopWake;

impl Wake for NoopWake {
    fn wake(self: Arc<Self>) {}
}

fn waker() -> Waker {
    Waker::from(Arc::new(NoopWake))
}

/// Spawns a coroutine. Pending futures are polled once at the start of each frame.
pub fn start<F>(future: F)
where
    F: Future<Output = ()> + 'static,
{
    TASKS.with(|tasks| tasks.borrow_mut().push(Box::pin(future)));
}

/// Waits for the next frame.
pub fn next_frame() -> NextFrame {
    NextFrame { polled: false }
}

pub struct NextFrame {
    polled: bool,
}

impl Future for NextFrame {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
        if self.polled {
            Poll::Ready(())
        } else {
            self.polled = true;
            Poll::Pending
        }
    }
}

pub(crate) fn run() {
    let waker = waker();
    let mut cx = Context::from_waker(&waker);
    TASKS.with(|tasks| {
        let mut tasks = tasks.borrow_mut();
        let mut i = 0;
        while i < tasks.len() {
            if tasks[i].as_mut().poll(&mut cx).is_ready() {
                let _ = tasks.swap_remove(i);
            } else {
                i += 1;
            }
        }
    });
}

pub fn active_count() -> usize {
    TASKS.with(|tasks| tasks.borrow().len())
}
