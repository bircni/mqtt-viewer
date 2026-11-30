//! The worker-to-owner event queue.
//!
//! Received messages wait here until the owner picks them up. The owner is usually a UI that only does so once
//! per frame, and a window that is minimized or hidden gets very few frames, so a busy broker can outpace it
//! for as long as the app runs. The queue therefore holds at most [`EVENT_QUEUE_BYTES`] of messages and drops
//! the oldest ones beyond that, so the newest value of every topic still gets through. Other events are never
//! dropped; they are rare and tiny.

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use super::Event;

/// Approximate bytes of messages the queue holds before it drops the oldest.
pub const EVENT_QUEUE_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug, Default)]
struct Pending {
    events: VecDeque<Event>,
    /// Approximate size of the messages in `events`.
    message_bytes: usize,
    /// Messages dropped since the owner was last told.
    dropped: u64,
}

#[derive(Debug)]
struct Shared {
    pending: Mutex<Pending>,
    ready: Condvar,
    limit: usize,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Pending> {
        // The data stays consistent even if a holder panicked: every update completes before unlocking.
        self.pending.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Creates a queue holding at most `limit` approximate bytes of messages.
pub(super) fn bounded(limit: usize) -> (EventSender, EventReceiver) {
    let shared = Arc::new(Shared { pending: Mutex::default(), ready: Condvar::new(), limit });
    (EventSender { shared: Arc::clone(&shared) }, EventReceiver { shared })
}

/// The worker's end.
#[derive(Debug)]
pub(super) struct EventSender {
    shared: Arc<Shared>,
}

impl EventSender {
    /// Queues `event`, dropping the oldest queued messages when the byte limit is exceeded.
    pub(super) fn send(&self, event: Event) {
        let mut pending = self.shared.lock();
        if let Event::Messages(messages) = &event {
            pending.message_bytes += messages.iter().map(crate::message::Message::approx_size).sum::<usize>();
        }
        pending.events.push_back(event);
        evict(&mut pending, self.shared.limit);
        drop(pending);
        self.shared.ready.notify_one();
    }
}

/// Drops messages, oldest first, until the queued messages fit into `limit`.
fn evict(pending: &mut Pending, limit: usize) {
    let mut index = 0;
    while pending.message_bytes > limit && index < pending.events.len() {
        let Event::Messages(messages) = &mut pending.events[index] else {
            index += 1;
            continue;
        };
        let excess = pending.message_bytes - limit;
        let (mut count, mut freed) = (0, 0);
        for message in messages.iter() {
            if freed >= excess {
                break;
            }
            freed += message.approx_size();
            count += 1;
        }
        messages.drain(..count);
        pending.message_bytes = pending.message_bytes.saturating_sub(freed);
        pending.dropped += count as u64;
        if messages.is_empty() {
            pending.events.remove(index);
        } else {
            index += 1;
        }
    }
}

/// The owner's end.
#[derive(Debug)]
pub(super) struct EventReceiver {
    shared: Arc<Shared>,
}

impl EventReceiver {
    /// The next event, without waiting. A pending drop report comes first.
    pub(super) fn try_recv(&self) -> Option<Event> {
        take(&mut self.shared.lock())
    }

    /// The next event, waiting up to `timeout` for one.
    pub(super) fn recv_timeout(&self, timeout: Duration) -> Option<Event> {
        let deadline = Instant::now().checked_add(timeout);
        let mut pending = self.shared.lock();
        loop {
            if let Some(event) = take(&mut pending) {
                return Some(event);
            }
            let remaining =
                deadline.map_or(Duration::MAX, |deadline| deadline.saturating_duration_since(Instant::now()));
            if remaining.is_zero() {
                return None;
            }
            pending = self.shared.ready.wait_timeout(pending, remaining).unwrap_or_else(PoisonError::into_inner).0;
        }
    }

    /// Approximate bytes of messages waiting to be picked up.
    pub(super) fn queued_bytes(&self) -> usize {
        self.shared.lock().message_bytes
    }
}

fn take(pending: &mut Pending) -> Option<Event> {
    if pending.dropped > 0 {
        return Some(Event::Dropped { messages: std::mem::take(&mut pending.dropped) });
    }
    let event = pending.events.pop_front()?;
    if let Event::Messages(messages) = &event {
        let bytes: usize = messages.iter().map(crate::message::Message::approx_size).sum();
        pending.message_bytes = pending.message_bytes.saturating_sub(bytes);
    }
    Some(event)
}
