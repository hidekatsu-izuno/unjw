//! TimerQueue schedules expiration separately from event dispatch. The caller
//! supplies a monotonic millisecond count for scheduling and wall time for events.
use crate::EventListenerList;
use std::{
    cell::Cell,
    collections::{BTreeMap, VecDeque},
    rc::Rc,
};
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimerEvent {
    pub command: Option<String>,
    pub when: i64,
}
pub struct Timer {
    delay: Cell<u64>,
    initial_delay: Cell<u64>,
    repeats: Cell<bool>,
    coalesce: Cell<bool>,
    command: std::cell::RefCell<Option<String>>,
    notify: Cell<bool>,
    deadline: Cell<Option<(u64, u64)>>,
    pub listeners: EventListenerList<TimerEvent>,
}
impl Timer {
    pub fn new(delay: u64) -> Self {
        Self {
            delay: Cell::new(delay),
            initial_delay: Cell::new(delay),
            repeats: Cell::new(true),
            coalesce: Cell::new(true),
            command: Default::default(),
            notify: Cell::new(false),
            deadline: Cell::new(None),
            listeners: Default::default(),
        }
    }
    pub fn delay(&self) -> u64 {
        self.delay.get()
    }
    pub fn set_delay(&self, delay: u64) {
        self.delay.set(delay)
    }
    pub fn initial_delay(&self) -> u64 {
        self.initial_delay.get()
    }
    pub fn set_initial_delay(&self, delay: u64) {
        self.initial_delay.set(delay)
    }
    pub fn is_repeats(&self) -> bool {
        self.repeats.get()
    }
    pub fn set_repeats(&self, value: bool) {
        self.repeats.set(value)
    }
    pub fn is_coalesce(&self) -> bool {
        self.coalesce.get()
    }
    pub fn set_coalesce(&self, value: bool) {
        if !self.coalesce.replace(value) && value {
            self.notify.set(false);
        }
    }
    pub fn action_command(&self) -> Option<String> {
        self.command.borrow().clone()
    }
    pub fn set_action_command(&self, value: Option<String>) {
        self.command.replace(value);
    }
    pub fn is_running(&self) -> bool {
        self.deadline.get().is_some()
    }
    pub fn start(self: &Rc<Self>, queue: &mut TimerQueue, now: u64) {
        if !self.is_running() {
            queue.add(self, now.saturating_add(self.initial_delay()));
        }
    }
    pub fn stop(&self, queue: &mut TimerQueue) {
        self.notify.set(false);
        if let Some(k) = self.deadline.take() {
            queue.waiting.remove(&k);
        }
    }
    pub fn restart(self: &Rc<Self>, queue: &mut TimerQueue, now: u64) {
        self.stop(queue);
        self.start(queue, now);
    }
}
#[derive(Default)]
pub struct TimerQueue {
    sequence: u64,
    waiting: BTreeMap<(u64, u64), Rc<Timer>>,
    pending: VecDeque<Rc<Timer>>,
}
impl TimerQueue {
    fn add(&mut self, timer: &Rc<Timer>, time: u64) {
        let key = (time, self.sequence);
        self.sequence = self.sequence.wrapping_add(1);
        timer.deadline.set(Some(key));
        self.waiting.insert(key, timer.clone());
    }
    pub fn next_deadline(&self) -> Option<u64> {
        self.waiting.first_key_value().map(|(k, _)| k.0)
    }
    pub fn expire(&mut self, now: u64) {
        // Reschedule only after this batch so a zero delay cannot starve the queue.
        let mut again = vec![];
        while self.next_deadline().is_some_and(|time| time <= now) {
            let (_, timer) = self.waiting.pop_first().unwrap();
            timer.deadline.set(None);
            if !timer.notify.replace(true) || !timer.is_coalesce() {
                self.pending.push_back(timer.clone());
            }
            if timer.is_repeats() {
                again.push(timer);
            }
        }
        for timer in again {
            self.add(&timer, now.saturating_add(timer.delay()));
        }
    }
    pub fn dispatch(&mut self, when: i64) -> usize {
        let mut count = 0;
        while let Some(timer) = self.pending.pop_front() {
            if timer.notify.get() {
                timer.listeners.fire(TimerEvent {
                    when,
                    command: timer.action_command(),
                });
                count += 1;
                if timer.is_coalesce() {
                    timer.notify.set(false);
                }
            }
        }
        count
    }
}
impl Drop for TimerQueue {
    fn drop(&mut self) {
        for timer in self.waiting.values() {
            timer.deadline.set(None);
        }
    }
}
