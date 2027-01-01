//! One fresh store shared by discovery, enhancement, registration, synthesis and validation. Extension code comes from the
//! deployment being compiled, so it receives no application host capabilities.

use std::collections::{HashMap, HashSet};
use wasmtime::{
    ArrayRef, Caller, Collector, Config, Engine, Linker, Module, Rooted, Store, StoreLimits,
    StoreLimitsBuilder, ensure,
};

const MEMORY_BYTES: usize = 64 << 20;
const MAX_STRINGS: usize = 65_536;
const MAX_UNITS: usize = 4 << 20;
const FUEL: u64 = 20_000_000;
// Metadata handles cannot reach MAX_STRINGS because each registration
// consumes at least one string. Reserve a separate range for the bean classes.
const ENHANCED_BASE: usize = MAX_STRINGS;
const PARAMETER_BASE: usize = ENHANCED_BASE + MAX_STRINGS;
const DECLARING_BASE: usize = PARAMETER_BASE + MAX_STRINGS;

// Registration declarations share a slot with their owning bean.
const BEAN_BASE: usize = DECLARING_BASE + MAX_STRINGS;
const CLASS_BASE: usize = BEAN_BASE + MAX_STRINGS;
const SCOPE_BASE: usize = CLASS_BASE + MAX_STRINGS;
const PRODUCER_BASE: usize = SCOPE_BASE + MAX_STRINGS;
const OBSERVER_BASE: usize = PRODUCER_BASE + MAX_STRINGS;
const EVENT_BASE: usize = OBSERVER_BASE + MAX_STRINGS;
const BINDING_BASE: usize = EVENT_BASE + MAX_STRINGS;

#[derive(Clone, Debug)]
pub(super) struct Observer {
    pub(super) method: (String, String, u16),
    pub(super) parameters: Vec<String>,
    pub(super) position: usize,
    pub(super) event: String,
    pub(super) access: u16,
    pub(super) asynchronous: bool,
    pub(super) conditional: bool,
    pub(super) priority: i32,
    pub(super) transaction: String,
    pub(super) parameterized: bool,
}

#[derive(Clone, Debug)]
pub(super) struct Bean {
    pub(super) synthetic: bool,
    pub(super) declaring: String,
    pub(super) access: u16,
    pub(super) producer: Option<(String, String, u16)>,
    pub(super) observer: Option<Observer>,
    pub(super) interceptor: Option<(u32, Vec<String>)>,
    pub(super) scope: String,
    pub(super) normal: bool,
    pub(super) name: Option<String>,
    pub(super) alternative: bool,
    pub(super) priority: Option<i32>,
}

#[derive(Clone, Debug, PartialEq)]
pub(in crate::wasm::bytecode) enum Param {
    String(String),
    Boolean(bool),
    Int(i32),
    Long(i64),
    Double(u64),
    Class(String),
    Enum(String, String),
    Null,
    Array {
        descriptor: String,
        values: Vec<Param>,
        // This is a linker index, never a reference to a build-store object.
        slot: std::sync::OnceLock<u32>,
    },
}

#[derive(Debug, Default)]
pub(super) struct Synthetic {
    pub(super) observer: bool,
    pub(super) declaring: Option<String>,
    pub(super) asynchronous: bool,
    pub(super) phase: Option<String>,
    // Observers use the observed event class and observeWith callback here.
    pub(super) class: String,
    pub(super) types: Vec<String>,
    pub(super) qualifiers: Vec<String>,
    pub(super) scope: Option<String>,
    pub(super) creator: String,
    pub(super) disposer: Option<String>,
    pub(super) name: Option<String>,
    pub(super) priority: Option<i32>,
    pub(super) alternative: bool,
    pub(super) params: Vec<(String, Param)>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Discovery,
    Enhancement,
    Registration,
    Synthesis,
    Validation,
}

// The descriptor distinguishes overloaded methods and same-named fields.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct Target {
    // The selected bean owns the configuration. Its inherited members keep
    // the original declaring type for language model queries.
    pub(super) class: String,
    pub(super) declaring: String,
    pub(super) declaring_access: u16,
    pub(super) member: Option<(String, String)>,
    pub(super) access: u16,
    pub(super) parameters: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Output {
    pub(super) names: Vec<String>,
    // Each configuration contains the annotation class and its added markers.
    pub(super) metadata: Vec<(String, Vec<String>)>,
    pub(super) enhanced: Vec<(Target, Vec<String>)>,
    pub(super) parameters: Vec<(Target, usize, Vec<String>)>,
}

struct Discovery {
    phase: Phase,
    registrations: Vec<std::vec::IntoIter<Bean>>,
    beans: Vec<Bean>,
    synthetic: Vec<Synthetic>,
    parameter_key: Option<(i32, String)>,
    parameter_array: Option<(String, Vec<Param>)>,
    parameter_enum: Option<String>,
    // Each binding consumes one string. Keep its owner and index so the
    // registration and validation views can share the original name.
    binding_starts: Vec<usize>,
    bindings: Vec<(usize, usize)>,
    limits: StoreLimits,
    output: Output,
    strings: usize,
    units: usize,
    messages: Vec<(&'static str, i32, String)>,
    scanned: HashSet<String>,
    targets: Vec<std::vec::IntoIter<(Target, bool)>>,
    enhanced_handles: HashMap<Target, i32>,
    declaring_handles: HashMap<String, i32>,
    // Indexed by enhancement slot so repeated queries don't rehash guest names.
    declaring_by_target: Vec<Option<i32>>,
    parameter_handles: HashMap<(i32, usize), i32>,
    // Keep a method handle rather than cloning all its parameter names per lookup.
    parameters: Vec<(i32, usize, Vec<String>)>,
}

impl Discovery {
    fn push_parameter(&mut self, handle: i32, value: Param) -> wasmtime::Result<i32> {
        if let Some((_, values)) = &mut self.parameter_array {
            ensure!(
                self.parameter_key
                    .as_ref()
                    .is_some_and(|(id, _)| *id == handle),
                "mismatched CDI array owner"
            );
            values.push(value);
            return Ok(handle);
        }
        let (owner, key) = self
            .parameter_key
            .take()
            .ok_or_else(|| wasmtime::Error::msg("missing CDI synthetic parameter key"))?;
        ensure!(owner == handle, "mismatched CDI synthetic parameter owner");
        let bean = self
            .synthetic
            .get_mut(handle as usize)
            .ok_or_else(|| wasmtime::Error::msg("invalid CDI synthetic bean handle"))?;
        bean.params.push((key, value));
        Ok(handle)
    }

    // Every string, including duplicates and implicit markers, shares a budget.
    fn charge(&mut self, len: usize) -> wasmtime::Result<()> {
        ensure!(
            self.strings < MAX_STRINGS && len <= MAX_UNITS - self.units,
            "CDI discovery exceeded the output limit"
        );
        self.strings += 1;
        self.units += len;
        Ok(())
    }
}

fn message(
    mut caller: Caller<'_, Discovery>,
    level: i32,
    chars: Rooted<ArrayRef>,
) -> wasmtime::Result<()> {
    let len = chars.len(&caller)? as usize;
    caller.data_mut().charge(len)?;
    let mut units = vec![0; len];
    chars.copy_i16_range_to_slice(&mut caller, 0, &mut units)?;
    let text = String::from_utf16_lossy(&units);
    let state = caller.data_mut();
    let phase = match state.phase {
        Phase::Discovery => "@Discovery",
        Phase::Enhancement => "@Enhancement",
        Phase::Registration => "@Registration",
        Phase::Synthesis => "@Synthesis",
        Phase::Validation => "@Validation",
    };
    state.messages.push((phase, level, text));
    Ok(())
}

fn class_name(
    caller: &mut Caller<'_, Discovery>,
    chars: Rooted<ArrayRef>,
) -> wasmtime::Result<String> {
    ensure!(
        matches!(caller.data().phase, Phase::Discovery | Phase::Enhancement),
        "CDI deployment metadata is frozen during {}",
        match caller.data().phase {
            Phase::Registration => "registration",
            Phase::Synthesis => "synthesis",
            _ => "validation",
        }
    );
    let len = chars.len(&*caller)? as usize;
    // A JVM binary name has to fit in a CONSTANT_Utf8 entry.
    ensure!(
        len > 0 && len <= u16::MAX as usize,
        "invalid CDI scanned class name length"
    );
    caller.data_mut().charge(len)?;
    let mut units = vec![0; len];
    chars.copy_i16_range_to_slice(caller, 0, &mut units)?;
    String::from_utf16(&units)
        .map_err(|_| wasmtime::Error::msg("invalid UTF-16 in CDI scanned class name"))
}

fn add(mut caller: Caller<'_, Discovery>, chars: Rooted<ArrayRef>) -> wasmtime::Result<()> {
    let name = class_name(&mut caller, chars)?;
    let state = caller.data_mut();
    if state.scanned.insert(name.clone()) {
        state.output.names.push(name);
    }
    Ok(())
}

fn enhance_next(mut caller: Caller<'_, Discovery>, method: i32) -> wasmtime::Result<i32> {
    let state = caller.data_mut();
    ensure!(
        matches!(state.phase, Phase::Discovery | Phase::Enhancement),
        "CDI enhancement is closed"
    );
    state.phase = Phase::Enhancement;
    let candidates = state
        .targets
        .get_mut(method as usize)
        .ok_or_else(|| wasmtime::Error::msg("invalid CDI enhancement method"))?;
    let Some((target, _)) =
        candidates.find(|(t, discovered)| *discovered || state.scanned.contains(&t.class))
    else {
        return Ok(-1);
    };
    if let Some(&handle) = state.enhanced_handles.get(&target) {
        return Ok(handle);
    }
    state.charge(target.class.encode_utf16().count())?;
    state.charge(target.declaring.encode_utf16().count())?;
    if let Some((name, descriptor)) = &target.member {
        state.charge(name.encode_utf16().count())?;
        state.charge(descriptor.encode_utf16().count())?;
    }
    for param in &target.parameters {
        state.charge(param.encode_utf16().count())?;
    }
    let handle = (ENHANCED_BASE + state.output.enhanced.len()) as i32;
    let declaring = target.member.as_ref().map(|_| {
        *state
            .declaring_handles
            .entry(target.declaring.clone())
            .or_insert((DECLARING_BASE + state.output.enhanced.len()) as i32)
    });
    state.declaring_by_target.push(declaring);
    state.enhanced_handles.insert(target.clone(), handle);
    state.output.enhanced.push((target, Vec::new()));
    Ok(handle)
}

// Both synthetic builders contain only a slot in the current extension store.
// Copies of guest strings are charged to the same budget as discovery output.
fn synthetic(
    mut caller: Caller<'_, Discovery>,
    handle: i32,
    operation: i32,
    chars: Rooted<ArrayRef>,
    number: i32,
) -> wasmtime::Result<i32> {
    ensure!(
        caller.data().phase == Phase::Synthesis,
        "outside CDI synthesis"
    );
    let len = chars.len(&caller)? as usize;
    if matches!(operation, 0..=4 | 10 | 13 | 16 | 17 | 19) {
        ensure!(
            (1..=u16::MAX as usize).contains(&len),
            "invalid CDI synthetic class name length"
        );
    }
    caller.data_mut().charge(len)?;
    let mut units = vec![0; len];
    chars.copy_i16_range_to_slice(&mut caller, 0, &mut units)?;
    let value = String::from_utf16(&units)
        .map_err(|_| wasmtime::Error::msg("invalid UTF-16 in CDI synthetic component"))?;
    let state = caller.data_mut();
    // withParam emits the key and value consecutively, without calling user code.
    match operation {
        9 => return state.push_parameter(handle, Param::String(value)),
        11 => return state.push_parameter(handle, Param::Boolean(number != 0)),
        12 => return state.push_parameter(handle, Param::Int(number)),
        13 => return state.push_parameter(handle, Param::Class(value)),
        // Array elements use the scalar operations and the same discovery
        // budget. Only one dimension is exposed by the builder API.
        21 => {
            ensure!(
                state.parameter_array.is_none() && value.starts_with('['),
                "invalid CDI parameter array"
            );
            state.parameter_array = Some((value.replace('.', "/"), Vec::new()));
            return Ok(handle);
        }
        22 => {
            let (descriptor, values) = state
                .parameter_array
                .take()
                .ok_or_else(|| wasmtime::Error::msg("missing CDI parameter array"))?;
            return state.push_parameter(
                handle,
                Param::Array {
                    descriptor,
                    values,
                    slot: Default::default(),
                },
            );
        }
        23 => {
            ensure!(
                state.parameter_array.is_some(),
                "unexpected null CDI parameter"
            );
            return state.push_parameter(handle, Param::Null);
        }
        24 => {
            ensure!(
                state.parameter_enum.is_none(),
                "unfinished CDI enum parameter"
            );
            state.parameter_enum = Some(value.replace('.', "/"));
            return Ok(handle);
        }
        25 => {
            let class = state
                .parameter_enum
                .take()
                .ok_or_else(|| wasmtime::Error::msg("missing CDI enum type"))?;
            return state.push_parameter(handle, Param::Enum(class, value));
        }
        _ => {}
    }
    ensure!(
        state.parameter_key.is_none(),
        "missing CDI synthetic parameter value"
    );
    if matches!(operation, 0 | 16) {
        let slot = state.synthetic.len();
        state.synthetic.push(Synthetic {
            observer: operation == 16,
            class: value,
            ..Synthetic::default()
        });
        return Ok(slot as i32);
    }
    let component = state
        .synthetic
        .get_mut(handle as usize)
        .ok_or_else(|| wasmtime::Error::msg("invalid CDI synthetic bean handle"))?;
    match (operation, component.observer) {
        (1, false) => component.types.push(value),
        (2, _) => component.qualifiers.push(value),
        (3, false) => component.scope = Some(value),
        (4, false) | (19, true) => component.creator = value,
        (5, false) => component.name = Some(value),
        (6, _) => component.priority = Some(number),
        (7, false) => component.alternative = number != 0,
        (8, _) => state.parameter_key = Some((handle, value)),
        (10, false) => component.disposer = Some(value),
        (17, true) => component.declaring = Some(value),
        (18, true) => component.asynchronous = number != 0,
        (20, true) => {
            ensure!(
                matches!(
                    value.as_str(),
                    "IN_PROGRESS"
                        | "BEFORE_COMPLETION"
                        | "AFTER_COMPLETION"
                        | "AFTER_FAILURE"
                        | "AFTER_SUCCESS"
                ),
                "invalid CDI synthetic observer transaction phase"
            );
            component.phase = Some(value);
        }
        _ => {
            return Err(wasmtime::Error::msg(
                "invalid CDI synthetic builder operation",
            ));
        }
    }
    Ok(handle)
}

fn synthetic_wide(
    mut caller: Caller<'_, Discovery>,
    handle: i32,
    operation: i32,
    number: i64,
) -> wasmtime::Result<i32> {
    let state = caller.data_mut();
    ensure!(state.phase == Phase::Synthesis, "outside CDI synthesis");
    state.charge(0)?;
    let value = match operation {
        14 => Param::Long(number),
        15 => Param::Double(number as u64),
        _ => return Err(wasmtime::Error::msg("invalid CDI synthetic wide operation")),
    };
    state.push_parameter(handle, value)
}

fn register_next(mut caller: Caller<'_, Discovery>, method: i32) -> wasmtime::Result<i32> {
    let state = caller.data_mut();
    ensure!(
        state.phase == Phase::Registration,
        "outside CDI registration"
    );
    let candidates = state
        .registrations
        .get_mut(method as usize)
        .ok_or_else(|| wasmtime::Error::msg("invalid CDI registration method"))?;
    let Some(bean) = candidates.next() else {
        return Ok(-1);
    };
    state.charge(bean.declaring.encode_utf16().count())?;
    state.charge(bean.scope.encode_utf16().count())?;
    if let Some(name) = &bean.name {
        state.charge(name.encode_utf16().count())?;
    }
    if let Some((name, descriptor, _)) = &bean.producer {
        state.charge(name.encode_utf16().count())?;
        state.charge(descriptor.encode_utf16().count())?;
    }
    if let Some(observer) = &bean.observer {
        ensure!(
            observer.position < observer.parameters.len()
                || (bean.synthetic && observer.parameters.is_empty()),
            "invalid CDI event parameter"
        );
        for name in [
            &observer.method.0,
            &observer.method.1,
            &observer.event,
            &observer.transaction,
        ]
        .into_iter()
        .chain(&observer.parameters)
        {
            state.charge(name.encode_utf16().count())?;
        }
    }
    state.binding_starts.push(state.bindings.len());
    if let Some((_, names)) = &bean.interceptor {
        for (index, name) in names.iter().enumerate() {
            state.charge(name.encode_utf16().count())?;
            state.bindings.push((state.beans.len(), index));
        }
    }
    let handle = BEAN_BASE + state.beans.len();
    state.beans.push(bean);
    Ok(handle as i32)
}

fn method(output: &Output, handle: i32) -> wasmtime::Result<&Target> {
    (handle as usize)
        .checked_sub(ENHANCED_BASE)
        .and_then(|index| output.enhanced.get(index))
        .map(|(target, _)| target)
        .filter(|target| {
            target
                .member
                .as_ref()
                .is_some_and(|(_, desc)| desc.starts_with('('))
        })
        .ok_or_else(|| wasmtime::Error::msg("invalid CDI method handle"))
}

fn parameter_names(state: &Discovery, owner: i32) -> wasmtime::Result<&[String]> {
    if let Some(index) = (owner as usize).checked_sub(OBSERVER_BASE) {
        return state
            .beans
            .get(index)
            .and_then(|b| b.observer.as_ref())
            .map(|o| o.parameters.as_slice())
            .ok_or_else(|| wasmtime::Error::msg("invalid CDI observer method handle"));
    }
    Ok(&method(&state.output, owner)?.parameters)
}

fn parameter(
    mut caller: Caller<'_, Discovery>,
    owner: i32,
    position: i32,
) -> wasmtime::Result<i32> {
    parameter_handle(caller.data_mut(), owner, position as usize)
}

fn parameter_handle(state: &mut Discovery, owner: i32, position: usize) -> wasmtime::Result<i32> {
    if let Some(&handle) = state.parameter_handles.get(&(owner, position)) {
        return Ok(handle);
    }
    ensure!(
        position < parameter_names(state, owner)?.len(),
        "invalid CDI parameter position"
    );
    // Each distinct slot already consumed one string from the output budget.
    let handle = (PARAMETER_BASE + state.parameters.len()) as i32;
    state.parameters.push((owner, position, Vec::new()));
    state.parameter_handles.insert((owner, position), handle);
    Ok(handle)
}

fn parameter_owner(state: &Discovery, handle: i32) -> wasmtime::Result<(i32, usize)> {
    (handle as usize)
        .checked_sub(PARAMETER_BASE)
        .and_then(|index| state.parameters.get(index))
        .map(|&(owner, position, _)| (owner, position))
        .ok_or_else(|| wasmtime::Error::msg("invalid CDI parameter handle"))
}

fn declaration(state: &Discovery, handle: i32) -> wasmtime::Result<(&str, u16, bool)> {
    let output = &state.output;
    let index = handle as usize;
    if (BINDING_BASE..BINDING_BASE + MAX_STRINGS).contains(&index) {
        return state
            .bindings
            .get(index - BINDING_BASE)
            .and_then(|&(slot, binding)| {
                state.beans.get(slot)?.interceptor.as_ref()?.1.get(binding)
            })
            .map(|name| (name.as_str(), 0x2601, false))
            .ok_or_else(|| wasmtime::Error::msg("invalid CDI binding handle"));
    }
    if (BEAN_BASE..BINDING_BASE).contains(&index) {
        let bean = state
            .beans
            .get(index % MAX_STRINGS)
            .ok_or_else(|| wasmtime::Error::msg("invalid CDI bean handle"))?;
        return match index {
            0..CLASS_BASE => Ok((bean.name.as_deref().unwrap_or(""), 0, false)),
            CLASS_BASE..SCOPE_BASE => Ok((&bean.declaring, bean.access, false)),
            SCOPE_BASE..PRODUCER_BASE => Ok((&bean.scope, 0x2601, false)), // public annotation interface
            PRODUCER_BASE..OBSERVER_BASE => bean
                .producer
                .as_ref()
                .map(|(name, _, access)| (name.as_str(), *access, false))
                .ok_or_else(|| wasmtime::Error::msg("invalid CDI producer handle")),
            _ => bean
                .observer
                .as_ref()
                .map(|o| {
                    if index < EVENT_BASE {
                        (o.method.0.as_str(), o.method.2, false)
                    } else {
                        (o.event.as_str(), o.access, false)
                    }
                })
                .ok_or_else(|| wasmtime::Error::msg("invalid CDI observer handle")),
        };
    }
    if index >= DECLARING_BASE && handle >= 0 {
        let slot = index - DECLARING_BASE;
        return output
            .enhanced
            .get(slot)
            .filter(|_| state.declaring_by_target[slot] == Some(handle))
            .map(|(target, _)| (target.declaring.as_str(), target.declaring_access, false))
            .ok_or_else(|| wasmtime::Error::msg("invalid CDI declaring class handle"));
    }
    if index >= PARAMETER_BASE && handle >= 0 {
        let (owner, position) = parameter_owner(state, handle)?;
        return Ok((&parameter_names(state, owner)?[position], 0, false));
    }
    if index < ENHANCED_BASE {
        output
            .metadata
            .get(index)
            .map(|(name, _)| (name.as_str(), 0, false))
    } else {
        output
            .enhanced
            .get(index - ENHANCED_BASE)
            .map(|(target, _)| {
                // CDI MethodInfo exposes the declaring binary name for constructors.
                let (name, constructor) = match &target.member {
                    Some((name, _)) if name == "<init>" => (&target.declaring, true),
                    Some((name, _)) => (name, false),
                    None => (&target.class, false),
                };
                (name.as_str(), target.access, constructor)
            })
    }
    .ok_or_else(|| wasmtime::Error::msg("invalid CDI declaration handle"))
}

// Host work scanning a name is outside the guest's instruction count.
fn charge_read(caller: &mut Caller<'_, Discovery>, handle: i32) -> wasmtime::Result<()> {
    let cost = declaration(caller.data(), handle)?.0.len() as u64;
    let fuel = caller
        .get_fuel()?
        .checked_sub(cost)
        .ok_or_else(|| wasmtime::Error::msg("CDI name read exhausted fuel"))?;
    caller.set_fuel(fuel)
}

fn target_info(
    mut caller: Caller<'_, Discovery>,
    handle: i32,
    query: i32,
) -> wasmtime::Result<i32> {
    if query == 0 {
        charge_read(&mut caller, handle)?;
    }
    let (name, access, constructor) = declaration(caller.data(), handle)?;
    let index = handle as usize;
    if (BEAN_BASE..CLASS_BASE).contains(&index) {
        let slot = index - BEAN_BASE;
        let bean = &caller.data().beans[slot];
        return Ok(match query {
            0 if bean.name.is_none() => -1,
            0 => name.encode_utf16().count() as i32,
            5 => i32::from(bean.synthetic),
            6 if bean.synthetic => 3,
            6 => match &bean.producer {
                None => 0,
                Some((_, descriptor, _)) if descriptor.starts_with('(') => 1,
                Some(_) => 2,
            },
            7 => i32::from(bean.normal),
            8 => i32::from(bean.alternative),
            9 => bean.priority.unwrap_or_default(),
            10 => i32::from(bean.priority.is_some()),
            11 => (CLASS_BASE + slot) as i32,
            12 => (SCOPE_BASE + slot) as i32,
            13 if bean.producer.is_some() => (PRODUCER_BASE + slot) as i32,
            13 => -1,
            14..=21 => {
                let o = bean
                    .observer
                    .as_ref()
                    .ok_or_else(|| wasmtime::Error::msg("invalid CDI observer query"))?;
                let method = (OBSERVER_BASE + slot) as i32;
                match query {
                    14 | 15 if bean.synthetic => -1,
                    14 => method,
                    15 => {
                        let position = o.position;
                        return parameter_handle(caller.data_mut(), method, position);
                    }
                    16 => (EVENT_BASE + slot) as i32,
                    17 => i32::from(o.asynchronous),
                    18 => i32::from(o.conditional),
                    19 => o.priority,
                    // Match the TransactionPhase constants in bytecode/enums.rs.
                    20 => match o.transaction.as_str() {
                        "IN_PROGRESS" => 0,
                        "BEFORE_COMPLETION" => 1,
                        "AFTER_COMPLETION" => 2,
                        "AFTER_FAILURE" => 3,
                        "AFTER_SUCCESS" => 4,
                        _ => return Err(wasmtime::Error::msg("invalid CDI transaction phase")),
                    },
                    21 => i32::from(o.parameterized),
                    _ => unreachable!(),
                }
            }
            22 => bean
                .interceptor
                .as_ref()
                .map_or(-1, |(mask, _)| *mask as i32),
            23 => bean
                .interceptor
                .as_ref()
                .map_or(0, |(_, names)| names.len() as i32),
            24.. => {
                let binding = (query - 24) as usize;
                ensure!(
                    bean.interceptor
                        .as_ref()
                        .is_some_and(|(_, names)| binding < names.len()),
                    "invalid CDI interceptor binding index"
                );
                (BINDING_BASE + caller.data().binding_starts[slot] + binding) as i32
            }
            _ => return Err(wasmtime::Error::msg("invalid CDI bean query")),
        });
    }
    match query {
        5 if (PRODUCER_BASE..EVENT_BASE).contains(&index) => {
            Ok((CLASS_BASE + index % MAX_STRINGS) as i32)
        }
        0 => Ok(name.encode_utf16().count() as i32),
        1 => Ok(i32::from(access)),
        2 => Ok(i32::from(constructor)),
        3 => Ok(parameter_names(caller.data(), handle)?.len() as i32),
        4 => Ok(parameter_owner(caller.data(), handle)?.0),
        5 => (handle as usize)
            .checked_sub(ENHANCED_BASE)
            .and_then(|index| caller.data().declaring_by_target.get(index))
            .copied()
            .flatten()
            .ok_or_else(|| wasmtime::Error::msg("invalid CDI member handle")),
        _ => Err(wasmtime::Error::msg("invalid CDI declaration query")),
    }
}

fn target_name(
    mut caller: Caller<'_, Discovery>,
    handle: i32,
    chars: Rooted<ArrayRef>,
) -> wasmtime::Result<()> {
    charge_read(&mut caller, handle)?;
    let (name, _, _) = declaration(caller.data(), handle)?;
    let units: Vec<_> = name.encode_utf16().collect();
    ensure!(
        chars.len(&caller)? as usize == units.len(),
        "CDI name buffer length mismatch"
    );
    chars.copy_i16_range_from_slice(&mut caller, 0, &units)
}

fn register_meta(
    mut caller: Caller<'_, Discovery>,
    kind: i32,
    chars: Rooted<ArrayRef>,
) -> wasmtime::Result<i32> {
    let marker = match kind {
        0 => "jakarta.inject.Qualifier",
        1 => "jakarta.enterprise.inject.Stereotype",
        2 => "jakarta.interceptor.InterceptorBinding",
        _ => return Err(wasmtime::Error::msg("invalid CDI meta-annotation kind")),
    };
    let name = class_name(&mut caller, chars)?;
    let state = caller.data_mut();
    state.charge(marker.len())?;
    let index = state.output.metadata.len();
    state.output.metadata.push((name, vec![marker.into()]));
    Ok(index as i32)
}

fn add_meta(
    mut caller: Caller<'_, Discovery>,
    index: i32,
    chars: Rooted<ArrayRef>,
) -> wasmtime::Result<()> {
    let marker = class_name(&mut caller, chars)?;
    let state = caller.data_mut();
    let output = &mut state.output;
    let index = index as usize;
    let markers = if index >= PARAMETER_BASE {
        state
            .parameters
            .get_mut(index - PARAMETER_BASE)
            .map(|(_, _, markers)| markers)
    } else if index >= ENHANCED_BASE {
        output
            .enhanced
            .get_mut(index - ENHANCED_BASE)
            .map(|(_, markers)| markers)
    } else {
        output.metadata.get_mut(index).map(|(_, markers)| markers)
    }
    .ok_or_else(|| wasmtime::Error::msg("invalid CDI meta-annotation configuration"))?;
    markers.push(marker);
    Ok(())
}

// Retain the isolated store for registration and validation methods.
// This keeps provider fields, class initialization and the remaining fuel
// intact while the application linker resolves the injection graph.
pub(super) struct Validation {
    store: Store<Discovery>,
    register: Option<wasmtime::TypedFunc<(), ()>>,
    synthesize: Option<wasmtime::TypedFunc<(), ()>>,
    validate: Option<wasmtime::TypedFunc<(), ()>>,
}

impl Validation {
    pub(super) fn register(&mut self, lists: Vec<Vec<Bean>>) -> anyhow::Result<()> {
        if let Some(callback) = self.register.as_ref() {
            let state = self.store.data_mut();
            state.phase = Phase::Registration;
            state.registrations = lists.into_iter().map(Vec::into_iter).collect();
            callback.call(&mut self.store, ())?;
            // Keep captured declarations readable during validation.
            self.store.data_mut().registrations.clear();
        }
        Ok(())
    }

    pub(super) fn synthesize(&mut self) -> anyhow::Result<Vec<Synthetic>> {
        let Some(callback) = self.synthesize.take() else {
            return Ok(Vec::new());
        };
        self.store.data_mut().phase = Phase::Synthesis;
        callback.call(&mut self.store, ())?;
        let state = self.store.data_mut();
        anyhow::ensure!(
            state.parameter_key.is_none()
                && state.parameter_enum.is_none()
                && state.parameter_array.is_none(),
            "missing CDI synthetic parameter value"
        );
        let mut components = std::mem::take(&mut state.synthetic);
        for component in &mut components {
            anyhow::ensure!(
                !component.creator.is_empty(),
                "CDI synthetic {} {} is missing {}",
                if component.observer {
                    "observer"
                } else {
                    "bean"
                },
                component.class,
                if component.observer {
                    "observeWith"
                } else {
                    "createWith"
                }
            );
            // A later withParam on the same builder replaces the earlier value.
            let mut names = HashSet::new();
            component.params.reverse();
            component
                .params
                .retain(|(name, _)| names.insert(name.clone()));
            component.params.reverse();
        }
        Ok(components)
    }

    pub(super) fn run(mut self) -> anyhow::Result<()> {
        if let Some(callback) = self.validate {
            self.store.data_mut().phase = Phase::Validation;
            callback.call(&mut self.store, ())?;
        }
        report(self.store.data_mut())
    }
}

#[cfg(test)]
fn execute(bytes: &[u8], targets: Vec<Vec<(Target, bool)>>) -> anyhow::Result<Output> {
    let (out, validation) = prepare(bytes, targets)?;
    if let Some(validation) = validation {
        validation.run()?;
    }
    Ok(out)
}

fn discovery_module(engine: &Engine, bytes: &[u8]) -> anyhow::Result<Module> {
    #[cfg(feature = "compiler")]
    return Ok(Module::from_binary(engine, bytes)?);
    #[cfg(not(feature = "compiler"))]
    {
        let _ = (engine, bytes);
        anyhow::bail!("CDI discovery requires a compiler");
    }
}

fn discovery_linker(module: &Module) -> wasmtime::Result<Linker<Discovery>> {
    use unjw_host_abi::Import;
    let mut linker = Linker::new(module.engine());
    for import in module.imports() {
        if matches!(
            import.name(),
            "intern-primitive-class" | "intern-builtin-class"
        ) {
            // Discovery runs in a single module. Its mirror globals already
            // provide identity, with no other modules to intern against.
            linker.func_wrap(
                import.module(),
                import.name(),
                |mirror: Rooted<wasmtime::StructRef>| mirror,
            )?;
        } else if import.name() == Import::CdiScannedAdd.name() {
            linker.func_wrap(import.module(), import.name(), add)?;
        } else if import.name() == Import::CdiMetaRegister.name() {
            linker.func_wrap(import.module(), import.name(), register_meta)?;
        } else if import.name() == Import::CdiMetaAdd.name() {
            linker.func_wrap(import.module(), import.name(), add_meta)?;
        } else if import.name() == Import::CdiEnhanceNext.name() {
            linker.func_wrap(import.module(), import.name(), enhance_next)?;
        } else if import.name() == Import::CdiSynthetic.name() {
            linker.func_wrap(import.module(), import.name(), synthetic)?;
        } else if import.name() == Import::CdiSyntheticWide.name() {
            linker.func_wrap(import.module(), import.name(), synthetic_wide)?;
        } else if import.name() == Import::CdiRegisterNext.name() {
            linker.func_wrap(import.module(), import.name(), register_next)?;
        } else if import.name() == Import::CdiTargetInfo.name() {
            linker.func_wrap(import.module(), import.name(), target_info)?;
        } else if import.name() == Import::CdiParameter.name() {
            linker.func_wrap(import.module(), import.name(), parameter)?;
        } else if import.name() == Import::CdiTargetName.name() {
            linker.func_wrap(import.module(), import.name(), target_name)?;
        } else if import.name() == Import::CdiMessage.name() {
            linker.func_wrap(import.module(), import.name(), message)?;
        }
    }
    Ok(linker)
}

pub(super) fn prepare(
    bytes: &[u8],
    targets: Vec<Vec<(Target, bool)>>,
) -> anyhow::Result<(Output, Option<Validation>)> {
    let mut config = Config::new();
    config
        .wasm_gc(true)
        .wasm_exceptions(true)
        .collector(Collector::Copying)
        .consume_fuel(true)
        // The GC heap inherits the linear memory reservation and cannot
        // move to a larger reservation when its original space fills.
        .memory_reservation(MEMORY_BYTES as u64)
        .memory_may_move(false);
    let engine = Engine::new(&config)?;
    let module = discovery_module(&engine, bytes)?;
    let limits = StoreLimitsBuilder::new()
        .instances(1)
        .memories(1)
        .memory_size(MEMORY_BYTES)
        .tables(4)
        .table_elements(65_536)
        .trap_on_grow_failure(true)
        .build();
    let mut store = Store::new(
        &engine,
        Discovery {
            phase: Phase::Discovery,
            registrations: Vec::new(),
            beans: Vec::new(),
            synthetic: Vec::new(),
            parameter_key: None,
            parameter_array: None,
            parameter_enum: None,
            binding_starts: Vec::new(),
            bindings: Vec::new(),
            limits,
            output: Output::default(),
            strings: 0,
            units: 0,
            messages: Vec::new(),
            scanned: HashSet::new(),
            targets: targets.into_iter().map(Vec::into_iter).collect(),
            enhanced_handles: HashMap::new(),
            declaring_handles: HashMap::new(),
            declaring_by_target: Vec::new(),
            parameter_handles: HashMap::new(),
            parameters: Vec::new(),
        },
    );
    store.limiter(|state| &mut state.limits);
    store.set_fuel(FUEL)?;
    let mut linker = discovery_linker(&module)?;
    linker.define_unknown_imports_as_traps(&module)?;
    let instance = linker.instantiate(&mut store, &module)?;
    let discover = instance.get_typed_func::<(), ()>(&mut store, "discover")?;
    discover.call(&mut store, ())?;
    let register = instance
        .get_func(&mut store, "register")
        .map(|f| f.typed::<(), ()>(&store))
        .transpose()?;
    let synthesize = instance
        .get_func(&mut store, "synthesize")
        .map(|f| f.typed::<(), ()>(&store))
        .transpose()?;
    let validate = instance
        .get_func(&mut store, "validate")
        .map(|f| f.typed::<(), ()>(&store))
        .transpose()?;
    let state = store.data_mut();
    let pending = validate.is_some() || register.is_some() || synthesize.is_some();
    if !pending {
        report(state)?;
    }
    // Only changed slots need to leave the store. The linker uses the JVM
    // signature to resolve the owner, so no sibling names need copying.
    for slot in 0..state.parameters.len() {
        let (owner, position, markers) = &mut state.parameters[slot];
        let (owner, position, markers) = (*owner, *position, std::mem::take(markers));
        if markers.is_empty() {
            continue;
        }
        let target = method(&state.output, owner)?;
        let copied = target.class.len()
            + target.declaring.len()
            + target.member.as_ref().map_or(0, |(n, d)| n.len() + d.len());
        state.charge(copied)?;
        let target = method(&state.output, owner)?;
        let declaration = Target {
            class: target.class.clone(),
            declaring: target.declaring.clone(),
            declaring_access: target.declaring_access,
            member: target.member.clone(),
            access: target.access,
            parameters: Vec::new(),
        };
        state
            .output
            .parameters
            .push((declaration, position, markers));
    }
    if pending {
        // Captured ClassInfo and ParameterInfo objects can still query their
        // declarations in validation, even after the linker consumes its copy.
        state.targets.clear();
        state.enhanced_handles.clear();
        state.scanned.clear();
        let output = state.output.clone();
        Ok((
            output,
            Some(Validation {
                store,
                register,
                synthesize,
                validate,
            }),
        ))
    } else {
        Ok((store.into_data().output, None))
    }
}

fn report(state: &mut Discovery) -> anyhow::Result<()> {
    let mut errors = Vec::new();
    for (phase, level, text) in std::mem::take(&mut state.messages) {
        // Keep compiler diagnostics on one line, even for untrusted extensions.
        let text: String = text.chars().flat_map(|c| c.escape_debug()).collect();
        match level {
            0 => eprintln!("CDI {phase} info: {text}"),
            1 => eprintln!("CDI {phase} warning: {text}"),
            _ => errors.push(format!("{phase}: {text}")),
        }
    }
    anyhow::ensure!(
        errors.is_empty(),
        "CDI extensions reported {} errors:\n{}",
        errors.len(),
        errors.join("\n")
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    fn class(name: &str) -> super::Target {
        super::Target {
            class: name.into(),
            declaring: name.into(),
            declaring_access: 1,
            member: None,
            access: 1,
            parameters: Vec::new(),
        }
    }
    fn execute(bytes: &[u8]) -> anyhow::Result<super::Output> {
        super::execute(bytes, Vec::new())
    }
    use wasm_encoder::{
        BlockType, CodeSection, EntityType, ExportKind, ExportSection, Function, FunctionSection,
        ImportSection, Instruction as W, Module, RefType, StorageType, TypeSection, ValType,
    };

    #[test]
    fn discovery_host_abi() -> anyhow::Result<()> {
        use unjw_host_abi::{Import, MODULE};
        let mut types = TypeSection::new();
        let mut imports = ImportSection::new();
        for &import in Import::ALL {
            if import.name().starts_with("cdi-") {
                let (params, results) = import.signature();
                imports.import(MODULE, import.name(), EntityType::Function(types.len()));
                types.ty().function(params.iter().copied(), results.iter().copied());
            }
        }
        let mut wasm = Module::new();
        wasm.section(&types).section(&imports);
        let mut config = wasmtime::Config::new();
        config.wasm_gc(true);
        let engine = wasmtime::Engine::new(&config)?;
        let module = super::discovery_module(&engine, &wasm.finish())?;
        // Check before the discovery VM installs trap stubs for unrelated imports.
        super::discovery_linker(&module)?.instantiate_pre(&module)?;
        Ok(())
    }

    fn guest(body: &[W<'_>]) -> Vec<u8> {
        phased_guest(body, None)
    }

    fn phased_guest(body: &[W<'_>], validate: Option<&[W<'_>]>) -> Vec<u8> {
        callbacks(body, None, validate)
    }

    fn callbacks(
        body: &[W<'_>],
        register: Option<&[W<'_>]>,
        validate: Option<&[W<'_>]>,
    ) -> Vec<u8> {
        phased_callbacks(body, register, None, validate)
    }

    fn phased_callbacks(
        body: &[W<'_>],
        register: Option<&[W<'_>]>,
        synthesize: Option<&[W<'_>]>,
        validate: Option<&[W<'_>]>,
    ) -> Vec<u8> {
        let mut types = TypeSection::new();
        types.ty().array(&StorageType::I16, true);
        let chars = ValType::Ref(RefType {
            nullable: false,
            ..RefType::ARRAYREF
        });
        types.ty().function([chars], []);
        types.ty().function([], []);
        types.ty().function([ValType::I32, chars], [ValType::I32]);
        types.ty().function([ValType::I32, chars], []);
        types.ty().function([ValType::I32], [ValType::I32]);
        types
            .ty()
            .function([ValType::I32, ValType::I32], [ValType::I32]);
        types.ty().function(
            [ValType::I32, ValType::I32, chars, ValType::I32],
            [ValType::I32],
        );
        types
            .ty()
            .function([ValType::I32, ValType::I32, ValType::I64], [ValType::I32]);
        let mut imports = ImportSection::new();
        imports.import("test", "cdi-scanned-add", EntityType::Function(1));
        imports.import("test", "unavailable", EntityType::Function(2));
        imports.import("test", "cdi-meta-register", EntityType::Function(3));
        imports.import("test", "cdi-meta-add", EntityType::Function(4));
        imports.import("test", "cdi-enhance-next", EntityType::Function(5));
        imports.import("test", "cdi-target-info", EntityType::Function(6));
        imports.import("test", "cdi-target-name", EntityType::Function(4));
        imports.import("test", "cdi-parameter", EntityType::Function(6));
        let mut funcs = FunctionSection::new();
        funcs.function(2);
        let mut exports = ExportSection::new();
        imports.import("test", "cdi-message", EntityType::Function(4));
        imports.import("test", "cdi-register-next", EntityType::Function(5));
        imports.import("test", "cdi-synthetic", EntityType::Function(7));
        imports.import("test", "cdi-synthetic-wide", EntityType::Function(8));
        exports.export("discover", ExportKind::Func, imports.len());
        let mut func = Function::new([(1, ValType::I32), (1, ValType::Ref(RefType::ARRAYREF))]);
        for instr in body {
            func.instruction(instr);
        }
        func.instruction(&W::End);
        let mut code = CodeSection::new();
        code.function(&func);
        for (phase, callback) in [
            ("register", register),
            ("synthesize", synthesize),
            ("validate", validate),
        ] {
            let Some(callback) = callback else { continue };
            exports.export(phase, ExportKind::Func, imports.len() + funcs.len());
            funcs.function(2);
            let mut func = Function::new([(1, ValType::I32), (1, ValType::Ref(RefType::ARRAYREF))]);
            for instr in callback {
                func.instruction(instr);
            }
            func.instruction(&W::End);
            code.function(&func);
        }
        let mut module = Module::new();
        module
            .section(&types)
            .section(&imports)
            .section(&funcs)
            .section(&exports)
            .section(&code);
        module.finish()
    }

    fn string(body: &mut Vec<W<'static>>, value: &str) {
        let start = body.len();
        body.extend(value.encode_utf16().map(|u| W::I32Const(u.into())));
        body.push(W::ArrayNewFixed {
            array_type_index: 0,
            array_size: (body.len() - start) as u32,
        });
    }

    fn builder(commands: &[(i32, i32, &str, i32)]) -> Vec<W<'static>> {
        let mut body = Vec::new();
        for &(slot, op, value, number) in commands {
            body.extend([W::I32Const(slot), W::I32Const(op)]);
            string(&mut body, value);
            body.extend([
                W::I32Const(number),
                W::Call(10),
                W::I32Const(slot),
                W::I32Ne,
                W::If(BlockType::Empty),
                W::Unreachable,
                W::End,
            ]);
        }
        body
    }

    #[test]
    fn synthesis_only_keeps_builders_separate_and_runs_once() {
        let synthesis = builder(&[
            (0, 0, "app.A", 0),
            (1, 0, "app.B", 0),
            (0, 1, "app.Service", 0),
            (1, 2, "app.Qualified", 0),
            (0, 3, "app.Scope", 0),
            (0, 4, "app.Make", 0),
            (1, 4, "app.Other", 0),
            (1, 5, "🍵", 0),
            (0, 6, "", -8),
            (1, 7, "", 1),
            (0, 8, "key", 0),
            (0, 9, "first", 0),
            (0, 8, "key", 0),
            (0, 9, "last", 0),
        ]);
        let bytes = phased_callbacks(&[], None, Some(&synthesis), None);
        let mut vm = super::prepare(&bytes, vec![]).unwrap().1.unwrap();
        let beans = vm.synthesize().unwrap();
        assert_eq!(beans.len(), 2);
        assert_eq!(beans[0].class, "app.A");
        assert_eq!(beans[0].types, ["app.Service"]);
        assert_eq!(beans[0].scope.as_deref(), Some("app.Scope"));
        assert_eq!(beans[0].priority, Some(-8));
        assert_eq!(
            beans[0].params,
            vec![(
                String::from("key"),
                super::Param::String(String::from("last"))
            )]
        );
        assert_eq!(beans[1].qualifiers, ["app.Qualified"]);
        assert_eq!(beans[1].creator, "app.Other");
        assert_eq!(beans[1].name.as_deref(), Some("🍵"));
        assert!(beans[1].alternative);
        assert!(vm.synthesize().unwrap().is_empty());
        vm.run().unwrap();
    }

    #[test]
    fn synthesis_shares_builder_slots_between_observers_and_beans() {
        let synthesis = builder(&[
            (0, 16, "test.Message", 0),
            (1, 0, "test.Bean", 0),
            (2, 16, "test.Other", 0),
            (0, 17, "test.Listener", 0),
            (0, 6, "", 9),
            (0, 2, "test.Blue", 0),
            (0, 8, "key", 0),
            (0, 12, "", 77),
            (1, 4, "test.Make", 0),
            (2, 18, "", 1),
            (2, 19, "test.Async", 0),
            (0, 19, "test.Callback", 0),
            (0, 20, "AFTER_SUCCESS", 0),
        ]);
        let bytes = phased_callbacks(&[], None, Some(&synthesis), None);
        let mut vm = super::prepare(&bytes, vec![]).unwrap().1.unwrap();
        let components = vm.synthesize().unwrap();
        let first = &components[0];
        assert!(first.observer);
        assert_eq!(first.class, "test.Message");
        assert_eq!(first.declaring.as_deref(), Some("test.Listener"));
        assert_eq!(first.priority, Some(9));
        assert_eq!(first.qualifiers, ["test.Blue"]);
        assert_eq!(first.params, [("key".into(), super::Param::Int(77))]);
        assert_eq!(first.creator, "test.Callback");
        assert_eq!(first.phase.as_deref(), Some("AFTER_SUCCESS"));
        assert!(!first.asynchronous);
        assert!(!components[1].observer);
        assert_eq!(components[1].creator, "test.Make");
        assert!(components[2].asynchronous);
        assert_eq!(components[2].creator, "test.Async");
        assert!(components[2].phase.is_none());
        assert!(components[2].params.is_empty());
    }

    #[test]
    fn synthesis_keeps_disposer_and_typed_parameters() {
        use super::Param;
        let mut synthesis = builder(&[
            (0, 0, "app.A", 0),
            (0, 4, "app.Make", 0),
            (0, 10, "app.Release", 0),
            (0, 8, "flag", 0),
            (0, 11, "", 1),
            (0, 8, "count", 0),
            (0, 12, "", i32::MIN),
            (0, 8, "type", 0),
            (0, 13, "app.Helper", 0),
            (0, 8, "size", 0),
            (0, 9, "overwritten", 0),
        ]);
        let bits = 0xfff8_0000_0000_1234_u64;
        for (name, op, value) in [("size", 14, i64::MIN + 1), ("nan", 15, bits as i64)] {
            synthesis.extend(builder(&[(0, 8, name, 0)]));
            synthesis.extend([
                W::I32Const(0),
                W::I32Const(op),
                W::I64Const(value),
                W::Call(11),
                W::Drop,
            ]);
        }
        let bytes = phased_callbacks(&[], None, Some(&synthesis), None);
        let mut vm = super::prepare(&bytes, vec![]).unwrap().1.unwrap();
        let beans = vm.synthesize().unwrap();
        assert_eq!(beans[0].disposer.as_deref(), Some("app.Release"));
        assert_eq!(
            beans[0].params,
            vec![
                ("flag".into(), Param::Boolean(true)),
                ("count".into(), Param::Int(i32::MIN)),
                ("type".into(), Param::Class("app.Helper".into())),
                ("size".into(), Param::Long(i64::MIN + 1)),
                ("nan".into(), Param::Double(bits)),
            ]
        );
    }

    #[test]
    fn synthesis_wide_values_require_a_key_from_the_same_builder() {
        let wide = [
            W::I32Const(1),
            W::I32Const(14),
            W::I64Const(42),
            W::Call(11),
            W::Drop,
        ];
        let error = execute(&guest(&wide)).unwrap_err();
        assert!(format!("{error:#}").contains("outside CDI synthesis"));
        for (key, expected) in [
            (false, "missing CDI synthetic parameter key"),
            (true, "mismatched CDI synthetic parameter owner"),
        ] {
            let mut synthesis = builder(&[(0, 0, "app.A", 0), (1, 0, "app.B", 0)]);
            if key {
                synthesis.extend(builder(&[(0, 8, "size", 0)]));
            }
            synthesis.extend(wide.clone());
            let bytes = phased_callbacks(&[], None, Some(&synthesis), None);
            let mut vm = super::prepare(&bytes, vec![]).unwrap().1.unwrap();
            let error = vm.synthesize().unwrap_err();
            assert!(format!("{error:#}").contains(expected), "{error:#}");
        }
    }

    #[test]
    fn registration_runs_again_for_synthetic_beans_without_losing_earlier_handles() {
        let register = [W::I32Const(0), W::Call(9), W::Drop];
        let mut validate = vec![];
        for (slot, query, expected) in [(0, 5, 0), (1, 5, 1), (1, 6, 3)] {
            validate.extend([
                W::I32Const(super::BEAN_BASE as i32 + slot),
                W::I32Const(query),
                W::Call(5),
                W::I32Const(expected),
                W::I32Ne,
                W::If(BlockType::Empty),
                W::Unreachable,
                W::End,
            ]);
        }
        let synthesis = builder(&[(0, 0, "app.A", 0), (0, 4, "app.Make", 0)]);
        let bytes = phased_callbacks(&[], Some(&register), Some(&synthesis), Some(&validate));
        let mut vm = super::prepare(&bytes, vec![]).unwrap().1.unwrap();
        let mut bean = super::Bean {
            observer: None,
            ..observer_bean()
        };
        vm.register(vec![vec![bean.clone()]]).unwrap();
        vm.synthesize().unwrap();
        bean.synthetic = true;
        vm.register(vec![vec![bean]]).unwrap();
        vm.run().unwrap();
    }

    #[test]
    fn synthesis_rejects_wrong_phase_missing_creator_and_invalid_handles() {
        let invalid = builder(&[(0, 0, "app.A", 0)]);
        let error = execute(&guest(&invalid)).unwrap_err();
        assert!(format!("{error:#}").contains("outside CDI synthesis"));
        for (synthesis, expected) in [
            (invalid, "missing createWith"),
            (builder(&[(0, 16, "app.Event", 0)]), "missing observeWith"),
            (
                builder(&[(0, 16, "app.Event", 0), (0, 4, "app.Make", 0)]),
                "invalid CDI synthetic builder operation",
            ),
            (
                builder(&[(0, 0, "app.Bean", 0), (0, 19, "app.Callback", 0)]),
                "invalid CDI synthetic builder operation",
            ),
            (
                builder(&[(0, 16, "app.Event", 0), (0, 20, "UNKNOWN", 0)]),
                "invalid CDI synthetic observer transaction phase",
            ),
            (
                builder(&[(0, 4, "app.Make", 0)]),
                "invalid CDI synthetic bean handle",
            ),
            (
                builder(&[(0, 0, "app.A", 0), (0, 8, "name", 0)]),
                "missing CDI synthetic parameter value",
            ),
        ] {
            let bytes = phased_callbacks(&[], None, Some(&synthesis), None);
            let mut vm = super::prepare(&bytes, vec![]).unwrap().1.unwrap();
            let error = vm.synthesize().unwrap_err();
            assert!(format!("{error:#}").contains(expected), "{error:#}");
        }
    }

    #[test]
    fn registration_reports_without_validation_and_reads_producer_declarations() {
        let bean = super::Bean {
            interceptor: None,
            observer: None,
            synthetic: false,
            declaring: "test.A".into(),
            access: 17,
            scope: "test.Scope".into(),
            producer: Some(("produce".into(), "()I".into(), 9)),
            normal: true,
            alternative: true,
            name: Some("🍵".into()),
            priority: Some(-12),
        };
        let mut register = vec![W::I32Const(0), W::Call(9), W::LocalSet(0)];
        for (queries, expected) in [
            (&[0][..], 2),
            (&[6], 1),
            (&[7], 1),
            (&[8], 1),
            (&[9], -12),
            (&[10], 1),
            (&[11, 0], 6),
            (&[12, 0], 10),
            (&[13, 0], 7),
            (&[13, 1], 9),
            (&[13, 5, 1], 17),
        ] {
            register.push(W::LocalGet(0));
            for &q in queries {
                register.extend([W::I32Const(q), W::Call(5)]);
            }
            register.extend([
                W::I32Const(expected),
                W::I32Ne,
                W::If(BlockType::Empty),
                W::Unreachable,
                W::End,
            ]);
        }
        register.extend([
            W::I32Const(0),
            W::Call(9),
            W::I32Const(-1),
            W::I32Ne,
            W::If(BlockType::Empty),
            W::Unreachable,
            W::End,
        ]);
        register.extend([W::I32Const(2), W::LocalGet(0)]);
        string(&mut register, "xx");
        register.extend([
            W::LocalTee(1),
            W::RefAsNonNull,
            W::Call(6),
            W::LocalGet(1),
            W::RefAsNonNull,
            W::Call(8),
        ]);
        let bytes = callbacks(&[], Some(&register), None);
        let (_, pending) = super::prepare(&bytes, Vec::new()).unwrap();
        let mut pending = pending.unwrap();
        pending.register(vec![vec![bean]]).unwrap();
        let error = pending.run().unwrap_err().to_string();
        assert!(error.contains("@Registration: 🍵"), "{error}");
    }

    #[test]
    fn validation_can_read_unnamed_class_and_field_beans_after_registration() {
        let bean = super::Bean {
            interceptor: None,
            observer: None,
            synthetic: false,
            declaring: "test.A".into(),
            access: 1,
            scope: "test.Scope".into(),
            producer: None,
            normal: false,
            alternative: false,
            name: None,
            priority: None,
        };
        let field = super::Bean {
            producer: Some(("field".into(), "I".into(), 2)),
            ..bean.clone()
        };
        let register = [
            W::I32Const(0),
            W::Call(9),
            W::Drop,
            W::I32Const(1),
            W::Call(9),
            W::Drop,
        ];
        let mut validate = Vec::new();
        for (slot, query, expected) in [(0, 6, 0), (0, 13, -1), (1, 6, 2), (1, 0, -1), (1, 10, 0)] {
            validate.extend([
                W::I32Const(super::BEAN_BASE as i32 + slot),
                W::I32Const(query),
                W::Call(5),
                W::I32Const(expected),
                W::I32Ne,
                W::If(BlockType::Empty),
                W::Unreachable,
                W::End,
            ]);
        }
        let bytes = callbacks(&[], Some(&register), Some(&validate));
        let (_, pending) = super::prepare(&bytes, Vec::new()).unwrap();
        let mut pending = pending.unwrap();
        pending.register(vec![vec![bean], vec![field]]).unwrap();
        pending.run().unwrap();
    }

    fn observer_bean() -> super::Bean {
        super::Bean {
            synthetic: false,
            declaring: "test.Listener".into(),
            access: 17,
            scope: "test.Scope".into(),
            producer: None,
            interceptor: None,
            observer: Some(super::Observer {
                method: ("listen".into(), "(ILtest/Message;)V".into(), 4),
                parameters: vec!["first".into(), "message".into()],
                position: 1,
                event: "test.Message".into(),
                access: 1,
                asynchronous: false,
                conditional: true,
                priority: -19,
                transaction: "AFTER_FAILURE".into(),
                parameterized: true,
            }),
            normal: true,
            alternative: false,
            name: None,
            priority: None,
        }
    }

    #[test]
    fn synthetic_observer_registration_has_no_method_or_event_parameter() {
        let mut register = vec![W::I32Const(0), W::Call(9), W::LocalSet(0)];
        for (query, expected) in [(5, 1), (14, -1), (15, -1), (19, -19), (20, 3)] {
            register.extend([
                W::LocalGet(0),
                W::I32Const(query),
                W::Call(5),
                W::I32Const(expected),
                W::I32Ne,
                W::If(BlockType::Empty),
                W::Unreachable,
                W::End,
            ]);
        }
        let bytes = callbacks(&[], Some(&register), None);
        let mut vm = super::prepare(&bytes, vec![]).unwrap().1.unwrap();
        let mut bean = observer_bean();
        bean.synthetic = true;
        bean.observer.as_mut().unwrap().parameters.clear();
        vm.register(vec![vec![bean]]).unwrap();
    }

    #[test]
    fn interceptor_bindings_and_masks_survive_validation() {
        let mut register = Vec::new();
        for _ in 0..3 {
            register.extend([W::I32Const(0), W::Call(9), W::Drop]);
        }
        let mut validate = Vec::new();
        for (slot, queries, expected) in [
            (0, &[22][..], 0),
            (0, &[23], 1),
            (0, &[24, 0], 1),
            (1, &[22], -1),
            (1, &[23], 0),
            (2, &[22], 9),
            (2, &[23], 2),
            (2, &[24, 0], 2),
            (2, &[25, 0], 3),
            (2, &[25, 1], 0x2601),
        ] {
            validate.push(W::I32Const(super::BEAN_BASE as i32 + slot));
            for &query in queries {
                validate.extend([W::I32Const(query), W::Call(5)]);
            }
            validate.extend([
                W::I32Const(expected),
                W::I32Ne,
                W::If(BlockType::Empty),
                W::Unreachable,
                W::End,
            ]);
        }
        let ordinary = super::Bean {
            observer: None,
            ..observer_bean()
        };
        let first = super::Bean {
            interceptor: Some((0, vec!["A".into()])),
            ..ordinary.clone()
        };
        let second = super::Bean {
            interceptor: Some((9, vec!["BB".into(), "CCC".into()])),
            ..ordinary.clone()
        };
        let bytes = callbacks(&[], Some(&register), Some(&validate));
        let (_, pending) = super::prepare(&bytes, Vec::new()).unwrap();
        let mut pending = pending.unwrap();
        pending
            .register(vec![vec![first, ordinary, second]])
            .unwrap();
        pending.run().unwrap();
    }

    #[test]
    fn binding_query_cannot_reach_the_next_interceptor() {
        let register = [
            W::I32Const(0),
            W::Call(9),
            W::LocalSet(0),
            W::I32Const(0),
            W::Call(9),
            W::Drop,
            W::LocalGet(0),
            W::I32Const(25),
            W::Call(5),
            W::Drop,
        ];
        let bean = super::Bean {
            observer: None,
            interceptor: Some((1, vec!["A".into()])),
            ..observer_bean()
        };
        let bytes = callbacks(&[], Some(&register), None);
        let (_, pending) = super::prepare(&bytes, Vec::new()).unwrap();
        let error = pending
            .unwrap()
            .register(vec![vec![bean.clone(), bean]])
            .unwrap_err();
        assert!(
            format!("{error:#}").contains("invalid CDI interceptor binding index"),
            "{error:#}"
        );
    }

    #[test]
    fn observer_metadata_retains_method_and_parameter_identity_through_validation() {
        let register = [W::I32Const(0), W::Call(9), W::Drop];
        let mut validate = vec![W::I32Const(super::BEAN_BASE as i32), W::LocalSet(0)];
        for (queries, expected) in [
            (&[6][..], 0), // The observer belongs to a class bean.
            (&[14, 0], 6),
            (&[14, 1], 4),
            (&[14, 3], 2),
            (&[14, 5, 1], 17),
            (&[15, 0], 7),
            (&[15, 4, 0], 6),
            (&[16, 0], 12),
            (&[16, 1], 1),
            (&[17], 0),
            (&[18], 1),
            (&[19], -19),
            (&[20], 3),
            (&[21], 1),
        ] {
            validate.push(W::LocalGet(0));
            for &q in queries {
                validate.extend([W::I32Const(q), W::Call(5)]);
            }
            validate.extend([
                W::I32Const(expected),
                W::I32Ne,
                W::If(BlockType::Empty),
                W::Unreachable,
                W::End,
            ]);
        }
        // observerMethod().parameters().get(1) and eventParameter() share a handle.
        validate.extend([
            W::LocalGet(0),
            W::I32Const(14),
            W::Call(5),
            W::I32Const(1),
            W::Call(7),
            W::LocalGet(0),
            W::I32Const(15),
            W::Call(5),
            W::I32Ne,
            W::If(BlockType::Empty),
            W::Unreachable,
            W::End,
        ]);
        let bytes = callbacks(&[], Some(&register), Some(&validate));
        let (_, pending) = super::prepare(&bytes, Vec::new()).unwrap();
        let mut pending = pending.unwrap();
        pending.register(vec![vec![observer_bean()]]).unwrap();
        pending.run().unwrap();
    }

    #[test]
    fn observer_registration_rejects_invalid_event_parameters_and_ordinary_beans() {
        let register = [
            W::I32Const(0),
            W::Call(9),
            W::I32Const(15),
            W::Call(5),
            W::Drop,
        ];
        let bytes = callbacks(&[], Some(&register), None);
        let mut invalid = observer_bean();
        invalid.observer.as_mut().unwrap().position = 2;
        let ordinary = super::Bean {
            observer: None,
            ..observer_bean()
        };
        for (bean, expected) in [
            (invalid, "invalid CDI event parameter"),
            (ordinary, "invalid CDI observer query"),
        ] {
            let (_, pending) = super::prepare(&bytes, Vec::new()).unwrap();
            let error = pending.unwrap().register(vec![vec![bean]]).unwrap_err();
            assert!(format!("{error:#}").contains(expected), "{error:#}");
        }
    }

    #[test]
    fn registration_rejects_unknown_callbacks_and_late_metadata() {
        for (register, reason) in [
            (
                vec![W::I32Const(-1), W::Call(9), W::Drop],
                "invalid CDI registration method",
            ),
            (
                {
                    let mut r = Vec::new();
                    string(&mut r, "late.Bean");
                    r.push(W::Call(0));
                    r
                },
                "frozen during registration",
            ),
        ] {
            let bytes = callbacks(&[], Some(&register), Some(&[]));
            let (_, pending) = super::prepare(&bytes, Vec::new()).unwrap();
            let error = pending.unwrap().register(Vec::new()).unwrap_err();
            assert!(format!("{error:#}").contains(reason));
        }
    }

    #[test]
    fn validation_runs_late_and_reports_both_phases() {
        let mut discover = vec![W::I32Const(2)];
        string(&mut discover, "early");
        discover.push(W::Call(8));
        let mut validate = vec![W::I32Const(2)];
        string(&mut validate, "late");
        validate.push(W::Call(8));
        let bytes = phased_guest(&discover, Some(&validate));
        let (_, pending) = super::prepare(&bytes, Vec::new()).unwrap();
        let error = pending.unwrap().run().unwrap_err().to_string();
        assert!(error.contains("@Discovery: early"));
        assert!(error.contains("@Validation: late"));
    }

    #[test]
    fn validation_cannot_extend_the_finalized_scan() {
        let mut validate = Vec::new();
        string(&mut validate, "late.Bean");
        validate.push(W::Call(0));
        let bytes = phased_guest(&[], Some(&validate));
        let (out, pending) = super::prepare(&bytes, Vec::new()).unwrap();
        assert!(out.names.is_empty());
        let error = pending.unwrap().run().unwrap_err();
        assert!(format!("{error:#}").contains("frozen during validation"));
    }

    #[test]
    fn collects_utf16_from_gc_array() {
        let name = "example.日本語𐐀";
        let mut body = Vec::new();
        string(&mut body, name);
        body.push(W::Call(0));
        assert_eq!(execute(&guest(&body)).unwrap().names, [name]);
    }

    #[test]
    fn configurations_preserve_their_own_markers() {
        let mut body = Vec::new();
        for (kind, name) in [
            (0, "example.Blue"),
            (1, "example.Service"),
            (2, "example.Logged"),
        ] {
            body.push(W::I32Const(kind));
            string(&mut body, name);
            body.push(W::Call(2));
            if kind != 1 {
                body.push(W::Drop);
            }
        }
        // Apply the marker using the second handle after creating the third.
        string(&mut body, "jakarta.enterprise.context.Dependent");
        body.push(W::Call(3));
        let result = execute(&guest(&body)).unwrap();
        assert!(result.names.is_empty());
        assert_eq!(result.metadata[0].1, ["jakarta.inject.Qualifier"]);
        assert_eq!(result.metadata[1].0, "example.Service");
        assert_eq!(
            result.metadata[1].1,
            [
                "jakarta.enterprise.inject.Stereotype",
                "jakarta.enterprise.context.Dependent"
            ]
        );
        assert_eq!(
            result.metadata[2].1,
            ["jakarta.interceptor.InterceptorBinding"]
        );
    }

    #[test]
    fn enhancement_callbacks_share_only_their_target_configuration() {
        let mut body = Vec::new();
        string(&mut body, "example.Plain");
        body.push(W::Call(0));
        body.push(W::I32Const(0));
        string(&mut body, "example.Blue");
        body.extend([W::Call(2), W::Drop]);
        for (method, marker) in [
            (0, "example.First"),
            (0, "example.Second"),
            (1, "example.Third"),
        ] {
            body.extend([W::I32Const(method), W::Call(4)]);
            string(&mut body, marker);
            body.push(W::Call(3));
        }
        for method in [0, 1] {
            body.extend([
                W::I32Const(method),
                W::Call(4),
                W::I32Const(-1),
                W::I32Ne,
                W::If(BlockType::Empty),
                W::Unreachable,
                W::End,
            ]);
        }
        let targets = vec![
            vec![
                (class("example.Unlisted"), false),
                (class("example.Plain"), false),
                (class("example.Bean"), true),
            ],
            vec![(class("example.Plain"), false)],
        ];
        let result = super::execute(&guest(&body), targets).unwrap();
        assert_eq!(result.metadata[0].1, ["jakarta.inject.Qualifier"]);
        assert_eq!(result.enhanced.len(), 2);
        assert_eq!(result.enhanced[0].0.class, "example.Plain");
        assert_eq!(result.enhanced[0].1, ["example.First", "example.Third"]);
        assert_eq!(result.enhanced[1].0.class, "example.Bean");
        assert_eq!(result.enhanced[1].1, ["example.Second"]);
    }

    #[test]
    fn member_handles_distinguish_overloads_and_report_declaration_info() {
        let mut body = Vec::new();
        let mut targets = Vec::new();
        for (name, desc, access) in [
            ("<init>", "()V", 1),
            ("処理𐐀", "(I)V", 4),
            ("処理𐐀", "()V", 2),
            ("field", "I", 8),
        ] {
            let target = super::Target {
                member: Some((name.into(), desc.into())),
                access,
                ..class("example.Bean")
            };
            targets.push((target, true));
            body.extend([W::I32Const(0), W::Call(4), W::LocalSet(0)]);
            for (query, expected) in [(1, i32::from(access)), (2, i32::from(name == "<init>"))] {
                body.extend([
                    W::LocalGet(0),
                    W::I32Const(query),
                    W::Call(5),
                    W::I32Const(expected),
                    W::I32Ne,
                    W::If(BlockType::Empty),
                    W::Unreachable,
                    W::End,
                ]);
            }
            // Return the copied UTF-16 contents through the scanner, which deduplicates names.
            body.extend([
                W::LocalGet(0),
                W::LocalGet(0),
                W::I32Const(0),
                W::Call(5),
                W::ArrayNewDefault(0),
                W::LocalTee(1),
                W::RefAsNonNull,
                W::Call(6),
                W::LocalGet(1),
                W::RefAsNonNull,
                W::Call(0),
            ]);
        }
        let result = super::execute(&guest(&body), vec![targets]).unwrap();
        assert_eq!(result.enhanced.len(), 4);
        assert_eq!(result.names, ["example.Bean", "処理𐐀", "field"]);
    }

    fn constructor() -> super::Target {
        super::Target {
            member: Some(("<init>".into(), "(II)V".into())),
            parameters: vec!["left".into(), "右𐐀".into()],
            ..class("example.Pair")
        }
    }

    #[test]
    fn sibling_beans_share_declaring_info_but_not_configuration() {
        let mut body = Vec::new();
        let mut targets = Vec::new();
        for (index, bean) in ["example.One", "example.Two"].into_iter().enumerate() {
            targets.push((
                super::Target {
                    class: bean.into(),
                    declaring: "example.親".into(),
                    declaring_access: 1025,
                    member: Some(("init".into(), "(I)V".into())),
                    access: 2,
                    parameters: vec!["arg0".into()],
                },
                true,
            ));
            body.extend([W::I32Const(0), W::Call(4), W::I32Const(5), W::Call(5)]);
            if index == 0 {
                body.extend([
                    W::LocalTee(0),
                    W::I32Const(1),
                    W::Call(5),
                    W::I32Const(1025),
                    W::I32Ne,
                    W::If(BlockType::Empty),
                    W::Unreachable,
                    W::End,
                    W::LocalGet(0),
                    W::LocalGet(0),
                    W::I32Const(0),
                    W::Call(5),
                    W::ArrayNewDefault(0),
                    W::LocalTee(1),
                    W::RefAsNonNull,
                    W::Call(6),
                    W::LocalGet(1),
                    W::RefAsNonNull,
                    W::Call(0),
                ]);
            } else {
                body.extend([
                    W::LocalGet(0),
                    W::I32Ne,
                    W::If(BlockType::Empty),
                    W::Unreachable,
                    W::End,
                ]);
            }
        }
        body.extend([W::I32Const(1), W::Call(4), W::I32Const(0), W::Call(7)]);
        string(&mut body, "example.Blue");
        body.push(W::Call(3));
        let first = targets[0].clone();
        let result = super::execute(&guest(&body), vec![targets, vec![first]]).unwrap();
        assert_eq!(result.names, ["example.親"]);
        assert_eq!(result.enhanced.len(), 2);
        assert_eq!(result.parameters.len(), 1);
        let (target, position, markers) = &result.parameters[0];
        assert_eq!(target.class, "example.One");
        assert_eq!(target.declaring, "example.親");
        assert_eq!(target.declaring_access, 1025);
        assert_eq!(*position, 0);
        assert_eq!(markers, &["example.Blue"]);
    }

    #[test]
    fn class_handle_cannot_be_used_as_member() {
        let body = [
            W::I32Const(0),
            W::Call(4),
            W::I32Const(5),
            W::Call(5),
            W::Drop,
        ];
        let error =
            super::execute(&guest(&body), vec![vec![(class("example.Bean"), true)]]).unwrap_err();
        assert!(format!("{error:#}").contains("invalid CDI member handle"));
    }

    #[test]
    fn parameters_preserve_names_identity_and_position() {
        let mut body = vec![
            W::I32Const(0),
            W::Call(4),
            W::LocalTee(0),
            W::I32Const(3),
            W::Call(5),
            W::I32Const(2),
            W::I32Ne,
            W::If(BlockType::Empty),
            W::Unreachable,
            W::End,
        ];
        for (position, marker) in [
            (1, "example.Blue"),
            (0, "example.Red"),
            (1, "example.Green"),
        ] {
            body.extend([
                W::LocalGet(0),
                W::I32Const(position),
                W::Call(7),
                W::I32Const(4),
                W::Call(5),
                W::LocalGet(0),
                W::I32Ne,
                W::If(BlockType::Empty),
                W::Unreachable,
                W::End,
                W::LocalGet(0),
                W::I32Const(position),
                W::Call(7),
                W::LocalGet(0),
                W::I32Const(position),
                W::Call(7),
                W::I32Const(0),
                W::Call(5),
                W::ArrayNewDefault(0),
                W::LocalTee(1),
                W::RefAsNonNull,
                W::Call(6),
                W::LocalGet(1),
                W::RefAsNonNull,
                W::Call(0),
                W::LocalGet(0),
                W::I32Const(position),
                W::Call(7),
            ]);
            string(&mut body, marker);
            body.push(W::Call(3));
        }
        let result = super::execute(&guest(&body), vec![vec![(constructor(), true)]]).unwrap();
        assert_eq!(result.names, ["右𐐀", "left"]);
        assert_eq!(result.parameters.len(), 2);
        assert_eq!(result.parameters[0].0.member, constructor().member);
        assert_eq!(result.parameters[0].1, 1);
        assert_eq!(result.parameters[0].2, ["example.Blue", "example.Green"]);
        assert_eq!(result.parameters[1].1, 0);
        assert_eq!(result.parameters[1].2, ["example.Red"]);
        assert!(result.enhanced[0].1.is_empty());
    }

    #[test]
    fn rejects_invalid_parameter_owners_and_indices() {
        for (target, index, message) in [
            (constructor(), -1, "invalid CDI parameter position"),
            (constructor(), 2, "invalid CDI parameter position"),
            (class("example.Pair"), 0, "invalid CDI method handle"),
        ] {
            let body = [
                W::I32Const(0),
                W::Call(4),
                W::I32Const(index),
                W::Call(7),
                W::Drop,
            ];
            let error = super::execute(&guest(&body), vec![vec![(target, true)]]).unwrap_err();
            assert!(format!("{error:#}").contains(message));
        }
    }

    #[test]
    fn rejects_unknown_member_handle_and_incorrect_name_length() {
        let invalid = [W::I32Const(-1), W::I32Const(0), W::Call(5), W::Drop];
        let error = execute(&guest(&invalid)).unwrap_err();
        assert!(format!("{error:#}").contains("invalid CDI declaration handle"));
        let short = [
            W::I32Const(0),
            W::Call(4),
            W::I32Const(1),
            W::ArrayNewDefault(0),
            W::Call(6),
        ];
        let error =
            super::execute(&guest(&short), vec![vec![(class("example.Bean"), true)]]).unwrap_err();
        assert!(format!("{error:#}").contains("CDI name buffer length mismatch"));
    }

    #[test]
    fn rejects_unknown_enhancement_method() {
        let err = execute(&guest(&[W::I32Const(-1), W::Call(4), W::Drop])).unwrap_err();
        assert!(format!("{err:#}").contains("invalid CDI enhancement method"));
    }

    #[test]
    fn rejects_unknown_configuration() {
        let mut body = vec![W::I32Const(-1)];
        string(&mut body, "example.Marker");
        body.push(W::Call(3));
        let err = execute(&guest(&body)).unwrap_err();
        assert!(format!("{err:#}").contains("invalid CDI meta-annotation configuration"));
    }

    #[test]
    fn traps_unavailable_imports_and_bounds_execution() {
        assert!(execute(&guest(&[W::Call(1)])).is_err());
        let err = execute(&guest(&[W::Loop(BlockType::Empty), W::Br(0), W::End])).unwrap_err();
        assert!(format!("{err:#}").contains("fuel"));
        let too_long = [W::I32Const(65_536), W::ArrayNewDefault(0), W::Call(0)];
        let err = execute(&guest(&too_long)).unwrap_err();
        assert!(format!("{err:#}").contains("name length"));
    }
}
