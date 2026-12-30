//! Deadlines belong to the store. Tokio only wakes the event loop; all
//! guest references and Java callbacks stay on the owning thread.
use super::*;
use std::{
    collections::BTreeMap,
    hash::{DefaultHasher, Hasher},
};

type Key = (Instant, u64);

struct Timer {
    // The image polling the store may have no delayed tasks of its own.
    fire: TypedFunc<(i32, Ref, Ref), ()>,
    target: OwnedRooted<StructRef>,
    value: Option<OwnedRooted<EqRef>>,
    kind: i32,
    identity: Option<u64>,
}

#[derive(Default)]
pub(super) struct Deadlines {
    next: u64,
    queue: BTreeMap<Key, Timer>,
    by_target: HashMap<u64, Vec<Key>>,
    firing: bool,
}

impl Deadlines {
    pub(super) fn first(&self) -> Option<Instant> {
        self.queue.first_key_value().map(|(key, _)| key.0)
    }

    fn pop_due(&mut self, now: Instant) -> Option<Timer> {
        if self.first()? > now {
            return None;
        }
        let (key, timer) = self.queue.pop_first()?;
        if let Some(hash) = timer.identity
            && let Some(keys) = self.by_target.get_mut(&hash)
        {
            keys.retain(|entry| *entry != key);
            if keys.is_empty() {
                self.by_target.remove(&hash);
            }
        }
        Some(timer)
    }
}

impl<T: 'static> Machine<'_, '_, T> {
    fn identity(&self, target: Object) -> Result<u64> {
        let mut hash = DefaultHasher::new();
        target.ref_hash(&self.store, &mut hash)?;
        Ok(hash.finish())
    }

    pub(super) fn schedule(
        &mut self,
        target: Object,
        value: Ref,
        nanos: i64,
        kind: i32,
    ) -> Result<()> {
        let deadline = Instant::now() + Duration::from_nanos(nanos.max(0) as u64);
        let identity = if kind == TIMER_EXECUTE {
            None
        } else {
            Some(self.identity(target)?)
        };
        let timer = Timer {
            fire: self.exports.timer.clone().context("missing future timer callback")?,
            target: target.to_owned_rooted(&mut self.store)?,
            value: value
                .map(|v| v.to_owned_rooted(&mut self.store))
                .transpose()?,
            kind,
            identity,
        };
        let deadlines = &mut self.stages().deadlines;
        let key = (deadline, deadlines.next);
        deadlines.next = deadlines.next.wrapping_add(1);
        deadlines.queue.insert(key, timer);
        if let Some(hash) = identity {
            deadlines.by_target.entry(hash).or_default().push(key);
        }
        Ok(())
    }

    pub(super) fn cancel_deadlines(&mut self, target: Object) -> Result<()> {
        if self.stages().deadlines.by_target.is_empty() {
            return Ok(());
        }
        let hash = self.identity(target)?;
        let Some(keys) = self.stages().deadlines.by_target.remove(&hash) else {
            return Ok(());
        };
        for key in keys {
            let Some(timer) = self.stages().deadlines.queue.remove(&key) else {
                continue;
            };
            let candidate = timer.target.to_rooted(&mut self.store);
            if !Rooted::ref_eq(&self.store, &target, &candidate)? {
                // A hash collision must not cancel an unrelated future.
                let deadlines = &mut self.stages().deadlines;
                deadlines.queue.insert(key, timer);
                deadlines.by_target.entry(hash).or_default().push(key);
            }
        }
        Ok(())
    }

    pub(super) fn fire_due(&mut self, wait: i64) -> Result<bool> {
        let nested = self.stages().deadlines.firing;
        // complete() polls the store before publishing its result. Let the
        // outer iteration dispatch other timers, except during a nested wait.
        if nested && wait == 0 {
            return Ok(false);
        }
        let now = Instant::now();
        let mut delivered = false;
        while let Some(timer) = self.stages().deadlines.pop_due(now) {
            self.stages().deadlines.firing = true;
            let result = {
                let mut scope = RootScope::new(&mut self.store);
                let target = timer.target.to_rooted(&mut scope).to_eqref();
                let value = timer.value.map(|v| v.to_rooted(&mut scope));
                timer.fire.call(&mut scope, (timer.kind, Some(target), value))
            };
            self.stages().deadlines.firing = nested;
            if let Err(error) = result {
                if !error.is::<ThrownException>() {
                    return Err(error);
                }
                // The delayed task has no caller to receive an executor rejection.
                self.store
                    .take_pending_exception()
                    .context("missing delayed task exception")?;
            }
            delivered = true;
        }
        Ok(delivered)
    }
}
