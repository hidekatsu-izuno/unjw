//! Build candidate lists once. Only cascades may pick a more specific
//! extractor from the runtime type. The active registrations belong to the
//! validator, so they must be checked on each path.
use super::*;

pub(in crate::wasm::bytecode::bean_validation) struct Choice {
    pub(in crate::wasm::bytecode::bean_validation) argument: Option<u8>,
    pub(in crate::wasm::bytecode::bean_validation) standard: Option<container::Kind>,
    slots: Vec<usize>,
    selected: bool,
}

impl Choice {
    pub(in crate::wasm::bytecode::bean_validation) fn fixed(
        slot: usize,
        argument: Option<u8>,
    ) -> Self {
        Self {
            argument,
            standard: None,
            slots: vec![slot],
            selected: true,
        }
    }
}

impl Extractors {
    fn declared(&self, name: &str, slot: usize) -> bool {
        self.bindings
            .get(name)
            .is_some_and(|all| all.iter().any(|b| b.slot == slot))
    }

    fn specializes(&self, specific: usize, general: usize) -> bool {
        let name = &self.providers[specific].container;
        let parent = &self.providers[general].container;
        name != parent
            && (self.declared(name, general)
                || self
                    .subtypes
                    .get(parent)
                    .is_some_and(|all| all.iter().any(|(slot, _)| *slot == specific)))
    }

    pub(in crate::wasm::bytecode::bean_validation) fn choices(
        &self,
        name: &str,
        argument: Option<u8>,
        cascade: bool,
    ) -> Option<Choice> {
        let mut slots: Vec<_> = self
            .bindings
            .get(name)
            .into_iter()
            .flatten()
            .filter(|b| b.argument == argument)
            .map(|b| b.slot)
            .collect();
        if cascade && let Some(subtypes) = self.subtypes.get(name) {
            slots.extend(
                subtypes
                    .iter()
                    .filter(|(_, arg)| *arg == argument)
                    .map(|(slot, _)| *slot),
            );
        }
        if slots.is_empty() {
            return None;
        }
        Some(self.ranked(argument, slots))
    }

    pub(super) fn ranked(&self, argument: Option<u8>, mut slots: Vec<usize>) -> Choice {
        // Strict subtypes have all the bindings of their ancestors plus at
        // least their own. Visit them first to avoid false ambiguity in diamonds.
        if slots.len() > 1 {
            let applicable = slots.clone();
            slots.sort_by_cached_key(|&s| {
                std::cmp::Reverse(
                    applicable
                        .iter()
                        .filter(|&&p| self.specializes(s, p))
                        .count(),
                )
            });
        }
        Choice {
            argument,
            standard: None,
            slots,
            selected: false,
        }
    }

    // Leave either a constant provider index or the local holding the chosen
    // index for extractValues. The layer's index is free until the callback.
    pub(in crate::wasm::bytecode::bean_validation) fn choose<R: Read + Seek>(
        &self,
        name: &str,
        choice: &Choice,
        local: u32,
        implicit: bool,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<(W<'static>, bool)> {
        if let [slot] = choice.slots.as_slice()
            && self.declared(name, *slot)
        {
            let optional = !choice.selected && *slot >= self.services;
            if optional {
                Self::missing(*slot, l, c)?;
            }
            return Ok((W::I32Const(*slot as i32), optional));
        }

        c.extend([W::I32Const(-1), W::LocalSet(local), W::Block(EMPTY)]);
        for (i, &slot) in choice.slots.iter().enumerate() {
            c.push(W::Block(EMPTY));
            for &prior in &choice.slots[..i] {
                if self.specializes(prior, slot) {
                    c.extend([
                        W::LocalGet(local),
                        W::I32Const(prior as i32),
                        W::I32Eq,
                        W::BrIf(0),
                    ]);
                }
            }
            if !self.declared(name, slot) {
                let ty = l.classes.load(&self.providers[slot].container)?;
                c.push(W::LocalGet(CURRENT));
                l.type_test(ty, c);
                c.extend([W::I32Eqz, W::BrIf(0)]);
            }
            if slot >= self.services {
                Self::missing(slot, l, c)?;
                c.push(W::BrIf(0));
            }
            if i > 0 {
                c.extend([W::LocalGet(local), W::I32Const(-1), W::I32Ne, W::If(EMPTY)]);
                if implicit {
                    // No unique maximally specific extractor. Validate the wrapper.
                    c.extend([W::I32Const(-1), W::LocalSet(local), W::Br(2)]);
                } else {
                    throw(B(DeclarationException), l, c);
                }
                c.push(W::End);
            }
            c.extend([W::I32Const(slot as i32), W::LocalSet(local), W::End]);
        }
        c.extend([W::End, W::LocalGet(local), W::I32Const(-1), W::I32Eq]);
        Ok((W::LocalGet(local), true))
    }
}
