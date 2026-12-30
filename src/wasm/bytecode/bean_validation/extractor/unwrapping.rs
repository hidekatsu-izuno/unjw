//! Decide implicit unwrapping from the registered implementation. The
//! catalogue can contain multiple implementations in the same extraction slot.
use super::*;
use std::collections::{BTreeSet, HashMap};

impl Extractors {
    pub(in crate::wasm::bytecode::bean_validation) fn index_defaults<R: Read + Seek>(
        &mut self,
        children: &HashMap<String, Vec<String>>,
        l: &mut Linker<R>,
    ) -> Result<()> {
        for provider in &mut self.providers {
            if !children.contains_key(&provider.implementation)
                && provider
                    .alternates
                    .iter()
                    .all(|name| name == &provider.implementation)
            {
                continue;
            }
            let mut pending = vec![&provider.implementation];
            pending.extend(&provider.alternates);
            let mut seen = BTreeSet::new();
            while let Some(name) = pending.pop() {
                if !seen.insert(name) {
                    continue;
                }
                if let Some(subclasses) = children.get(name) {
                    pending.extend(subclasses);
                }
                if let Some(file) = l.classes.bean_file(name)
                    && providers::unwrap_by_default(&file)?
                {
                    provider.automatic.push(name.clone());
                }
            }
            // Keep single-policy slots free of runtime class comparisons.
            if provider.automatic.len() == seen.len() {
                provider.unwrap = true;
                provider.automatic.clear();
            } else {
                provider.unwrap = false;
            }
        }
        Ok(())
    }

    pub(in crate::wasm::bytecode::bean_validation) fn unwrapping(
        &self,
        name: &str,
        explicit: bool,
    ) -> Option<Choice> {
        let all = self.bindings.get(name)?;
        if !explicit
            && !all.iter().any(|b| {
                let p = &self.providers[b.slot];
                p.unwrap || !p.automatic.is_empty()
            })
        {
            return None;
        }
        // Even a manual extractor can shadow a less specific automatic one.
        Some(self.ranked(None, all.iter().map(|b| b.slot).collect()))
    }

    pub(in crate::wasm::bytecode::bean_validation) fn emit_unwrapped<R: Read + Seek>(
        &self,
        choice: &Choice,
        name: &str,
        explicit: bool,
        arguments: &[String],
        rule: &index::Rule,
        key: PathName,
        layers: &mut Vec<container::Layer>,
        registry: &custom::Registry,
        depth: &mut usize,
        local: u32,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<bool> {
        *depth = (*depth).max(layers.len() + 1);
        c.push(W::Block(EMPTY));
        let (selected, optional) = self.choose(name, choice, local, !explicit, l, c)?;
        if optional {
            c.push(W::BrIf(0));
        }
        let fixed = !optional && (explicit || self.providers[self.bindings[name][0].slot].unwrap);
        for binding in &self.bindings[name] {
            let slot = binding.slot;
            let p = &self.providers[slot];
            if !explicit && !p.unwrap && p.automatic.is_empty() {
                continue;
            }
            if !fixed {
                c.extend([
                    selected.clone(),
                    W::I32Const(slot as i32),
                    W::I32Eq,
                    W::If(EMPTY),
                ]);
            }
            if !explicit && !p.automatic.is_empty() {
                let engine = l.builtin_instance(B(Engine));
                let array = l.classes.load("[Ljava/lang/Object;")?;
                field(engine, 1, 0, c);
                c.extend([
                    cast(array),
                    W::I32Const(slot as i32),
                    W::ArrayGet(array),
                    W::Call(virtual_call(Builtin::Object, "getClass", CLASS, l)?),
                    W::LocalSet(TEMP),
                ]);
                for (i, implementation) in p.automatic.iter().enumerate() {
                    let class = l.classes.load(implementation)?;
                    c.extend([
                        W::LocalGet(TEMP),
                        W::Call(l.class_mirror(class).1),
                        W::RefEq,
                    ]);
                    if i != 0 {
                        c.push(W::I32Or);
                    }
                }
                c.extend([W::I32Eqz, W::BrIf(1)]);
            }
            let (layer, resume) = container::enter_custom(
                Choice::fixed(slot, binding.argument),
                name,
                None,
                layers,
                registry,
                l,
                c,
            )?;
            layers.push(layer);
            let extracted = binding
                .argument
                .and_then(|i| arguments.get(i as usize))
                .unwrap_or(&binding.extracted);
            registry.emit(rule, extracted, &[], Some(key), layers, l, c)?;
            layers.pop();
            self.finish(resume, c);
            // Skip the built-in or wrapper constraint when extraction ran.
            if !fixed {
                c.extend([W::Br(2), W::End]);
            }
        }
        c.push(W::End);
        Ok(fixed)
    }
}
