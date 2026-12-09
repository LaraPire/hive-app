//! The seam between the UI thread and background work.
//!
//! Everything slow (disk, processes, network) runs on a worker and reports back by queueing a
//! state change on the UI thread. Views never block.

use std::future::Future;
use std::sync::OnceLock;
use std::time::Duration;

use rune::AppHandle;
use tokio::runtime::Runtime;

use crate::app::State;

static HANDLE: OnceLock<AppHandle<State>> = OnceLock::new();
static RUNTIME: OnceLock<Runtime> = OnceLock::new();

pub fn install(handle: AppHandle<State>) {
    let _ = HANDLE.set(handle);
}

fn runtime() -> &'static Runtime {
    RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(3)
            .thread_name("hive-worker")
            .enable_all()
            .build()
            .expect("failed to start the background runtime")
    })
}

/// Queue a state change on the UI thread.
pub fn apply(f: impl FnOnce(&mut State) + Send + 'static) {
    if let Some(handle) = HANDLE.get() {
        handle.update(move |s, _| f(s));
    }
}

/// Like [`apply`], but the view is only redrawn when `f` returns true.
pub fn apply_if(f: impl FnOnce(&mut State) -> bool + Send + 'static) {
    if let Some(handle) = HANDLE.get() {
        handle.update_if(move |s, _| f(s));
    }
}

/// Run an async job, then hand its result to the UI thread.
pub fn run<T, Fut>(job: Fut, then: impl FnOnce(&mut State, T) + Send + 'static)
where
    T: Send + 'static,
    Fut: Future<Output = T> + Send + 'static,
{
    runtime().spawn(async move {
        let out = job.await;
        apply(move |s| then(s, out));
    });
}

/// Run blocking work on a worker thread, then hand its result to the UI thread.
pub fn blocking<T, F>(job: F, then: impl FnOnce(&mut State, T) + Send + 'static)
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    runtime().spawn_blocking(move || {
        let out = job();
        apply(move |s| then(s, out));
    });
}

/// Run `f` on a worker after `delay`.
pub fn later(delay: Duration, f: impl FnOnce() + Send + 'static) {
    runtime().spawn(async move {
        tokio::time::sleep(delay).await;
        f();
    });
}

/// Repeatedly run `f` on a worker every `every`.
pub fn every(every: Duration, mut f: impl FnMut() + Send + 'static) {
    runtime().spawn(async move {
        loop {
            tokio::time::sleep(every).await;
            f();
        }
    });
}

/// Spawn a fire-and-forget async task on the worker runtime.
pub fn spawn(fut: impl Future<Output = ()> + Send + 'static) {
    runtime().spawn(fut);
}
