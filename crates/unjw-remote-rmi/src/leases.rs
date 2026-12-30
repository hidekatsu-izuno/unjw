use super::Id;
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

pub const TERM: Duration = Duration::from_secs(600);

struct Reference {
    sequence: i64,
    deadline: Instant,
    live: bool,
}

struct Connection {
    serial: u64,
    registration: Option<Instant>,
    owners: HashMap<Vec<u8>, Reference>,
}

impl Connection {
    fn active(&mut self, now: Instant) -> bool {
        self.owners.retain(|_, r| r.deadline > now);
        match self.registration {
            Some(deadline) => deadline > now,
            None => self.owners.values().any(|r| r.live),
        }
    }
}

#[derive(Default)]
pub struct Leases {
    serial: u64,
    clients: HashMap<Id, Connection>,
}

impl Leases {
    pub fn clients_empty(&self) -> bool {
        self.clients.is_empty()
    }
    pub fn open(&mut self, id: Id, now: Instant) {
        self.serial += 1;
        self.clients.insert(
            id,
            Connection {
                serial: self.serial,
                registration: Some(now + TERM),
                owners: HashMap::new(),
            },
        );
    }

    pub fn lookup(&mut self, id: &Id, now: Instant) -> Option<u64> {
        let c = self.clients.get_mut(id)?;
        if c.active(now) {
            return Some(c.serial);
        }
        self.close(id);
        None
    }

    pub fn close(&mut self, id: &Id) {
        self.clients.remove(id);
    }

    pub fn sweep(&mut self, now: Instant) -> bool {
        self.clients.retain(|_, c| c.active(now));
        !self.clients.is_empty()
    }

    pub fn dirty(&mut self, ids: &[Id], sequence: i64, owner: &[u8], now: Instant) {
        self.sweep(now);
        // An empty target list still renews all references from this VM.
        for c in self.clients.values_mut() {
            if let Some(r) = c.owners.get_mut(owner) {
                r.deadline = now + TERM;
            }
        }
        for id in ids {
            let Some(c) = self.clients.get_mut(id) else {
                continue;
            };
            if c.owners.get(owner).is_some_and(|r| sequence <= r.sequence) {
                continue;
            }
            c.registration = None;
            c.owners.insert(
                owner.to_vec(),
                Reference {
                    sequence,
                    deadline: now + TERM,
                    live: true,
                },
            );
        }
    }

    pub fn clean(&mut self, ids: &[Id], sequence: i64, owner: &[u8], strong: bool, now: Instant) {
        for id in ids {
            let Some(c) = self.clients.get_mut(id) else {
                continue;
            };
            let previous = c.owners.get(owner);
            if previous.is_some_and(|r| sequence < r.sequence) {
                continue;
            }
            if strong {
                // Retain the sequence barrier against delayed dirty calls.
                c.owners.insert(
                    owner.to_vec(),
                    Reference {
                        sequence,
                        deadline: now + TERM,
                        live: false,
                    },
                );
            } else if previous.is_some_and(|r| r.live) {
                c.owners.remove(owner);
            }
            if !c.active(now) {
                self.close(id);
            }
        }
    }
}

#[test]
fn renewal_and_release() {
    let start = Instant::now();
    let mut l = Leases::default();
    let id = [1; 22];
    let abandoned = [2; 22];
    l.open(id, start);
    l.open(abandoned, start);
    l.dirty(&[id], i64::MIN, b"a", start);
    l.dirty(&[id], 7, b"b", start);
    l.clean(&[id], 6, b"b", false, start);
    l.clean(&[id], 3, b"a", true, start);
    l.dirty(&[id], 2, b"a", start);
    l.dirty(&[], 8, b"b", start + TERM / 2);
    assert!(l.sweep(start + TERM));
    assert_eq!(l.lookup(&abandoned, start + TERM), None);
    assert_eq!(l.lookup(&id, start + TERM), Some(1));
    assert!(!l.sweep(start + TERM + TERM / 2));
    l.dirty(&[id], 9, b"b", start + TERM * 2);
    assert!(!l.sweep(start + TERM * 2));

    l.open(id, start);
    for owner in [b"a", b"b"] {
        l.dirty(&[id], 1, owner, start);
    }
    l.clean(&[id], 2, b"a", true, start);
    l.dirty(&[id], 1, b"a", start);
    l.clean(&[id], 2, b"b", false, start);
    assert!(!l.sweep(start));
}
