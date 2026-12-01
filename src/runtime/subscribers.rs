//! The programs subscribed to a running instance's events over the control socket
//! (`{"command": "subscribe"}`): each gets every event, in order, or is told how many it missed.

use crate::socket::protocol::Notification;
use crossbeam_channel::{Receiver, Sender, TrySendError};

/// How many events wait for a subscriber that has not read them yet. A subscriber further behind
/// misses the events past this, and is told how many before the next one it gets.
pub const QUEUE: usize = 1024;

/// One subscriber: the queue its connection reads from, and how many events it has missed
/// since it last took one.
struct Subscriber {
    queue: Sender<Notification>,
    missed: u64,
}

#[derive(Default)]
pub struct Subscribers {
    subscribers: Vec<Subscriber>,
}

impl Subscribers {
    /// A new subscriber, with a queue of `capacity` events: the end its connection reads.
    pub fn subscribe(&mut self, capacity: usize) -> Receiver<Notification> {
        let (queue, events) = crossbeam_channel::bounded(capacity);
        self.subscribers.push(Subscriber { queue, missed: 0 });
        events
    }

    /// Gives `event` to every subscriber. A subscriber whose queue is full misses it, and the
    /// next event it takes is preceded by how many it missed. A subscriber whose connection has
    /// ended is dropped.
    pub fn publish(&mut self, event: Notification) {
        self.subscribers.retain_mut(|subscriber| {
            if subscriber.missed > 0 {
                match subscriber.queue.try_send(Notification::Missed {
                    count: subscriber.missed,
                }) {
                    Ok(()) => subscriber.missed = 0,
                    Err(TrySendError::Full(_)) => {
                        subscriber.missed += 1;
                        return true;
                    }
                    Err(TrySendError::Disconnected(_)) => return false,
                }
            }
            match subscriber.queue.try_send(event.clone()) {
                Ok(()) => true,
                Err(TrySendError::Full(_)) => {
                    subscriber.missed += 1;
                    true
                }
                Err(TrySendError::Disconnected(_)) => false,
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(id: &str) -> Notification {
        Notification::LayoutShown {
            layout_id: id.to_string(),
        }
    }

    #[test]
    fn a_subscriber_that_falls_behind_is_told_how_many_events_it_missed() {
        let mut subscribers = Subscribers::default();
        let slow = subscribers.subscribe(2);
        let fast = subscribers.subscribe(16);
        for id in ["a", "b", "c", "d", "e"] {
            subscribers.publish(layout(id));
        }
        // The slow subscriber's queue held two; it missed the other three.
        assert_eq!(
            slow.try_iter().collect::<Vec<_>>(),
            [layout("a"), layout("b")]
        );
        subscribers.publish(layout("f"));
        assert_eq!(
            slow.try_iter().collect::<Vec<_>>(),
            [Notification::Missed { count: 3 }, layout("f")]
        );
        assert_eq!(
            fast.try_iter().collect::<Vec<_>>(),
            ["a", "b", "c", "d", "e", "f"].map(layout)
        );
    }

    #[test]
    fn what_is_missed_while_the_count_waits_is_counted_too() {
        let mut subscribers = Subscribers::default();
        let slow = subscribers.subscribe(1);
        subscribers.publish(layout("a"));
        subscribers.publish(layout("b"));
        assert_eq!(slow.try_recv(), Ok(layout("a")));
        // The count takes the one free place, so "c" is missed too, and counted.
        subscribers.publish(layout("c"));
        assert_eq!(slow.try_recv(), Ok(Notification::Missed { count: 1 }));
        subscribers.publish(layout("d"));
        assert_eq!(slow.try_recv(), Ok(Notification::Missed { count: 1 }));
        subscribers.publish(layout("e"));
        assert_eq!(slow.try_recv(), Ok(Notification::Missed { count: 1 }));
        assert!(slow.try_recv().is_err());
    }

    #[test]
    fn a_subscriber_whose_connection_ended_is_dropped() {
        let mut subscribers = Subscribers::default();
        let gone = subscribers.subscribe(4);
        drop(gone);
        subscribers.publish(layout("a"));
        assert!(subscribers.subscribers.is_empty());
    }
}
