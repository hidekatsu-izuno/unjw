//! Java class relations shared by the Wasm instances in a store.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use std::{
    collections::{HashMap, HashSet},
    mem,
};

use unjw::wasm::dynamic_class::{MIRROR_COMPONENT, MIRROR_ID, MIRROR_NAME, MIRROR_SUPERCLASS};
use wasmtime::{
    Caller, Func, Result, RootScope, Rooted, StructRef, Val, WeakGcRef, error::Context,
};

use super::{
    super::{dynamic_classes::string_units, object::Payload},
    key,
};

type Mirror = Rooted<StructRef>;

#[derive(Clone, Copy)]
pub(super) struct SyntheticMethod {
    pub function: Func,
    pub classifier: Func,
}

struct Class {
    mirror: WeakGcRef,
    parents: Vec<WeakGcRef>,
    builtin_name: Option<String>,
    portable: bool,
    synthetic_methods: Option<HashMap<String, SyntheticMethod>>,
}

#[derive(Default)]
pub(super) struct Hierarchies(HashMap<u64, Vec<Class>>);

impl Hierarchies {
    pub(super) fn refresh<T>(&mut self, caller: &mut Caller<'_, T>) -> Result<()> {
        for class in mem::take(&mut self.0).into_values().flatten() {
            let mut scope = RootScope::new(&mut *caller);
            if let Some(mirror) = class.mirror.upgrade(&mut scope)? {
                self.0.entry(key(&scope, &mirror)?).or_default().push(class);
            }
        }
        Ok(())
    }

    pub(super) fn register<T>(
        &mut self,
        caller: &mut Caller<'_, T>,
        mirror: Mirror,
        mut parents: Vec<WeakGcRef>,
        builtin: bool,
        portable: bool,
    ) -> Result<()> {
        if self.find(caller, mirror)?.is_some() {
            return Ok(());
        }
        if let Some(parent) = read_mirror(caller, mirror, MIRROR_SUPERCLASS)? {
            parents.push(WeakGcRef::new(&mut *caller, parent.to_anyref())?);
        }
        let builtin_name = if builtin {
            let name = mirror.payload_field(&mut *caller, MIRROR_NAME as usize)?;
            let name = string_units(caller, name)?.context("missing builtin class name")?;
            Some(String::from_utf16_lossy(&name))
        } else {
            None
        };
        let mirror = mirror.to_anyref();
        let hash = key(&*caller, &mirror)?;
        let mirror = WeakGcRef::new(&mut *caller, mirror)?;
        self.0.entry(hash).or_default().push(Class {
            mirror,
            parents,
            builtin_name,
            portable,
            synthetic_methods: None,
        });
        Ok(())
    }

    pub(super) fn portable_builtin<T>(
        &self,
        caller: &mut Caller<'_, T>,
        mirror: Mirror,
    ) -> Result<Option<&str>> {
        Ok(self
            .find(caller, mirror)?
            .filter(|class| class.portable)
            .and_then(|class| class.builtin_name.as_deref()))
    }

    pub(super) fn proxy_interfaces<T>(
        &self,
        caller: &mut Caller<'_, T>,
        mirror: Mirror,
    ) -> Result<Vec<Val>> {
        let proxy = self
            .find(caller, mirror)?
            .context("missing proxy class hierarchy")?;
        let (_, interfaces) = proxy
            .parents
            .split_last()
            .context("proxy has no superclass")?;
        interfaces
            .iter()
            .map(|interface| {
                let interface = interface
                    .upgrade(&mut *caller)?
                    .context("unloaded proxy interface")?;
                Ok(Val::AnyRef(Some(interface.into())))
            })
            .collect()
    }

    pub(super) fn register_synthetic_method<T>(
        &mut self,
        caller: &mut Caller<'_, T>,
        mirror: Mirror,
        name: String,
        method: SyntheticMethod,
    ) -> Result<()> {
        let (hash, index) = self
            .find_index(caller, mirror)?
            .context("missing synthetic class hierarchy")?;
        self.0.get_mut(&hash).expect("registered class hierarchy")[index]
            .synthetic_methods
            .get_or_insert_with(HashMap::new)
            .insert(name, method);
        Ok(())
    }

    pub(super) fn has_synthetic_methods<T>(
        &self,
        caller: &mut Caller<'_, T>,
        mirror: Mirror,
    ) -> Result<bool> {
        Ok(self
            .find(caller, mirror)?
            .is_some_and(|class| class.synthetic_methods.is_some()))
    }

    pub(super) fn synthetic_method<T>(
        &self,
        caller: &mut Caller<'_, T>,
        mirror: Mirror,
        name: &str,
    ) -> Result<Option<SyntheticMethod>> {
        Ok(self
            .find(caller, mirror)?
            .and_then(|class| class.synthetic_methods.as_ref())
            .and_then(|methods| methods.get(name))
            .copied())
    }

    pub(super) fn assignable<T>(
        &self,
        caller: &mut Caller<'_, T>,
        mut actual: Mirror,
        mut target: Mirror,
    ) -> Result<i32> {
        loop {
            if Rooted::ref_eq(&*caller, &actual, &target)? {
                return Ok(1);
            }
            let Some(component) = read_mirror(caller, target, MIRROR_COMPONENT)? else {
                break;
            };
            let Some(element) = read_mirror(caller, actual, MIRROR_COMPONENT)? else {
                return Ok(0);
            };
            actual = element;
            target = component;
        }
        for mirror in [actual, target] {
            if mirror
                .payload_field(&mut *caller, MIRROR_ID as usize)?
                .unwrap_i32()
                < 0
            {
                return Ok(0);
            }
        }
        let Some(target_class) = self.find(caller, target)? else {
            return Ok(-1);
        };
        let target_builtin = target_class.builtin_name.as_deref();
        if target_builtin == Some("java.lang.Object") {
            return Ok(1);
        }
        if read_mirror(caller, actual, MIRROR_COMPONENT)?.is_some() {
            return Ok(i32::from(matches!(
                target_builtin,
                Some("java.lang.Cloneable" | "java.io.Serializable")
            )));
        }
        self.inherits(caller, actual, Some(target), target_builtin)
    }

    pub(super) fn portable_builtin_assignable<T>(
        &self,
        caller: &mut Caller<'_, T>,
        actual: Mirror,
        target: &str,
    ) -> Result<bool> {
        if self.portable_builtin(caller, actual)?.is_none() {
            return Ok(false);
        }
        self.builtin_assignable(caller, actual, target)
    }

    pub(super) fn builtin_assignable<T>(
        &self,
        caller: &mut Caller<'_, T>,
        actual: Mirror,
        target: &str,
    ) -> Result<bool> {
        Ok(target == "java.lang.Object" || self.inherits(caller, actual, None, Some(target))? == 1)
    }

    fn inherits<T>(
        &self,
        caller: &mut Caller<'_, T>,
        actual: Mirror,
        target: Option<Mirror>,
        target_builtin: Option<&str>,
    ) -> Result<i32> {
        // find_index checks mirror identity even on a hash collision. These
        // slots are stable for this immutable walk, never across a refresh.
        let mut visited = HashSet::new();
        let mut pending = vec![actual];
        let mut complete = true;
        while let Some(actual) = pending.pop() {
            if let Some(target) = target
                && Rooted::ref_eq(&*caller, &actual, &target)?
            {
                return Ok(1);
            }
            let Some((hash, index)) = self.find_index(caller, actual)? else {
                complete = false;
                continue;
            };
            let class = &self.0[&hash][index];
            if target_builtin.is_some() && class.builtin_name.as_deref() == target_builtin {
                return Ok(1);
            }
            if class.parents.is_empty() || !visited.insert((hash, index)) {
                continue;
            }
            for parent in &class.parents {
                if let Some(parent) = parent.upgrade(&mut *caller)? {
                    pending.push(
                        parent
                            .rooted_struct(&mut *caller)?
                            .context("invalid class supertype")?,
                    );
                } else {
                    complete = false;
                }
            }
        }
        Ok(if complete { 0 } else { -1 })
    }

    fn find<T>(&self, caller: &mut Caller<'_, T>, mirror: Mirror) -> Result<Option<&Class>> {
        Ok(self
            .find_index(caller, mirror)?
            .map(|(hash, index)| &self.0[&hash][index]))
    }

    fn find_index<T>(
        &self,
        caller: &mut Caller<'_, T>,
        mirror: Mirror,
    ) -> Result<Option<(u64, usize)>> {
        let hash = key(&*caller, &mirror.to_anyref())?;
        for (index, class) in self.0.get(&hash).into_iter().flatten().enumerate() {
            if let Some(candidate) = class.mirror.upgrade(&mut *caller)?
                && Rooted::ref_eq(&*caller, &mirror.to_anyref(), &candidate)?
            {
                return Ok(Some((hash, index)));
            }
        }
        Ok(None)
    }
}

pub(super) fn matches_depth<T>(
    caller: &mut Caller<'_, T>,
    mut mirror: Mirror,
    depth: usize,
) -> Result<bool> {
    for _ in 0..depth {
        let Some(parent) = read_mirror(caller, mirror, MIRROR_SUPERCLASS)? else {
            return Ok(false);
        };
        mirror = parent;
    }
    Ok(read_mirror(caller, mirror, MIRROR_SUPERCLASS)?.is_none())
}

fn read_mirror<T>(
    caller: &mut Caller<'_, T>,
    mirror: Mirror,
    field: u32,
) -> Result<Option<Mirror>> {
    let field = mirror.payload_field(&mut *caller, field as usize)?;
    let Some(value) = field.unwrap_anyref() else {
        return Ok(None);
    };
    Ok(Some(
        value.rooted_struct(&mut *caller)?.context("invalid class mirror")?,
    ))
}
