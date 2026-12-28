//! Blocking disk jobs stay owned by the operation future, including on drop.
use share_domain::Error;
use std::{
    future::Future,
    pin::Pin,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    task::{Context, Poll, Wake, Waker},
    thread::{self, Thread},
};
use tokio::{
    runtime::{Handle, RuntimeFlavor},
    task::{JoinError, JoinHandle},
};

pub(crate) struct Cancellation(Arc<AtomicBool>);

impl Cancellation {
    pub(crate) fn check(&self) -> Result<(), Error> {
        if self.0.load(Ordering::Acquire) {
            Err(Error::Conflict)
        } else {
            Ok(())
        }
    }
}

/// Synchronous destruction must finish owned I/O. Hand off a multithread
/// worker while waiting; current-thread callers retain synchronous drop.
pub(crate) fn section<F: FnOnce() -> T, T>(operation: F) -> T {
    match Handle::try_current().map(|handle| handle.runtime_flavor()) {
        Ok(RuntimeFlavor::MultiThread) => tokio::task::block_in_place(operation),
        _ => operation(),
    }
}

struct ThreadWake(Thread);

impl Wake for ThreadWake {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.0.unpark();
    }
}

fn join<T>(mut handle: JoinHandle<T>) -> Result<T, JoinError> {
    let waker = Waker::from(Arc::new(ThreadWake(thread::current())));
    let mut context = Context::from_waker(&waker);
    loop {
        match Pin::new(&mut handle).poll(&mut context) {
            Poll::Ready(result) => return result,
            Poll::Pending => thread::park(),
        }
    }
}

struct Job<T> {
    handle: Option<JoinHandle<Result<T, Error>>>,
    cancelled: Arc<AtomicBool>,
}

impl<T> Drop for Job<T> {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take() {
            self.cancelled.store(true, Ordering::Release);
            // Abort can stop a queued job, but cannot interrupt a started disk
            // syscall. Join the actual task so its input/output guards and
            // unpublished Stage have been destroyed before this drop ends.
            handle.abort();
            section(move || drop(join(handle)));
        }
    }
}

pub(crate) async fn run<T, F>(operation: F) -> Result<T, Error>
where
    T: Send + 'static,
    F: FnOnce(&Cancellation) -> Result<T, Error> + Send + 'static,
{
    let cancelled = Arc::new(AtomicBool::new(false));
    let cancellation = Cancellation(cancelled.clone());
    let handle = tokio::task::spawn_blocking(move || {
        cancellation.check()?;
        operation(&cancellation)
    });
    let mut job = Job {
        handle: Some(handle),
        cancelled,
    };
    let result = job.handle.as_mut().ok_or(Error::Conflict)?.await;
    job.handle.take();
    result.map_err(|_| Error::Io)?
}
