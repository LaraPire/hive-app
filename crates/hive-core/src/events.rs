//! Progress/log events published by long-running operations.
//!
//! Installers, project scaffolders, tunnels and shells report progress while they
//! run. They publish through an [`EventSink`]; the UI subscribes once at start-up
//! with [`subscribe`] and turns each [`Event`] into a state change.

use std::convert::Infallible;
use std::sync::{Arc, Mutex, OnceLock};

use serde::Serialize;
use serde_json::Value;

/// One published event: a channel name plus a JSON payload.
#[derive(Clone, Debug)]
pub struct Event {
    pub name: String,
    pub payload: Value,
}

type Subscriber = Arc<dyn Fn(&Event) + Send + Sync>;

fn subscribers() -> &'static Mutex<Vec<Subscriber>> {
    static SUBSCRIBERS: OnceLock<Mutex<Vec<Subscriber>>> = OnceLock::new();
    SUBSCRIBERS.get_or_init(|| Mutex::new(Vec::new()))
}

/// Register a callback that receives every event published from now on.
pub fn subscribe(callback: impl Fn(&Event) + Send + Sync + 'static) {
    if let Ok(mut list) = subscribers().lock() {
        list.push(Arc::new(callback));
    }
}

/// A cheap, cloneable handle used by operations to publish events.
#[derive(Clone, Copy, Debug, Default)]
pub struct EventSink;

impl EventSink {
    pub fn new() -> Self {
        Self
    }

    /// Publish `payload` on channel `name`. Never fails: an event nobody
    /// listens to is simply dropped.
    pub fn emit<S: Serialize>(&self, name: &str, payload: S) -> Result<(), Infallible> {
        let payload = serde_json::to_value(payload).unwrap_or(Value::Null);
        let event = Event { name: name.to_string(), payload };
        let listeners: Vec<Subscriber> = subscribers()
            .lock()
            .map(|list| list.clone())
            .unwrap_or_default();
        for listener in listeners {
            listener(&event);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn subscribers_receive_published_events() {
        static SEEN: AtomicUsize = AtomicUsize::new(0);
        subscribe(|e| {
            if e.name == "events-test" {
                SEEN.fetch_add(1, Ordering::SeqCst);
            }
        });
        EventSink::new().emit("events-test", "hello").unwrap();
        assert_eq!(SEEN.load(Ordering::SeqCst), 1);
    }
}
