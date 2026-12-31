//! Startup updates to the servlet deployment's routing and filter mappings.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use std::{borrow::Cow, collections::HashMap};

use indexmap::IndexSet;
use unjw::wasm::archive_runtime::{
    DISPATCH_REQUEST, DISPATCH_TYPES, FilterMapping, FilterTarget, Import, MODULE,
    servlet_registration_mappings as abi, valid_url_pattern,
};
use wasmtime::{ArrayRefPre, Caller, Linker, Result, Rooted, StorageType, StructRef, Val, ValType};

use super::{GuestArray, Host, Routing};
use crate::runtime_cli::{
    archive::object::{Payload, PayloadAllocator},
    binary_servlet::parameters::text_values,
};

pub(super) fn link(linker: &mut Linker<Host>) -> Result<()> {
    linker.func_wrap(MODULE, Import::ServletRegister.name(), register_servlet)?;
    linker.func_wrap(MODULE, Import::ServletWebSocketAdd.name(), add_websocket)?;
    linker.func_wrap(
        MODULE,
        Import::ServletWebSocketRegister.name(),
        register_websocket,
    )?;
    linker.func_wrap(
        MODULE,
        Import::ServletRegistrationMappings.name(),
        registration_mappings,
    )?;
    linker.func_wrap(
        MODULE,
        Import::ServletFilterMappingAdd.name(),
        add_filter_mapping,
    )?;
    linker.func_wrap(MODULE, Import::ServletStartupOrder.name(), startup_order)?;
    Ok(())
}

mod security;

fn register_websocket(
    mut caller: Caller<'_, Host>,
    class: GuestArray,
    path: GuestArray,
) -> Result<()> {
    wasmtime::ensure!(caller.data().starting, "WebSocket deployment has finished");
    insert_websocket(&mut caller, class, path, false)
}

// Explicit registration is a Java API. Return failures to the guest so that
// a listener can catch DeploymentException and continue with another path.
fn add_websocket(
    mut caller: Caller<'_, Host>,
    operation: i32,
    class: GuestArray,
    path: GuestArray,
) -> Result<i32> {
    use unjw::wasm::archive_runtime::websocket_routes as ws;
    if operation == ws::SELECT_ANNOTATED {
        wasmtime::ensure!(caller.data().starting, "WebSocket deployment has finished");
        insert_websocket(&mut caller, class, path, true)?;
        return Ok(0);
    }
    if !caller.data().starting {
        return Ok(ws::ALREADY_DEPLOYED);
    }
    wasmtime::ensure!(
        matches!(operation, ws::ADD_CONFIG | ws::ADD_ANNOTATED),
        "invalid WebSocket registration"
    );
    Ok(i32::from(
        insert_websocket(&mut caller, class, path, operation == ws::ADD_ANNOTATED).is_err(),
    ))
}

fn insert_websocket(
    caller: &mut Caller<'_, Host>,
    class: GuestArray,
    path: GuestArray,
    annotated: bool,
) -> Result<()> {
    use crate::runtime_cli::archive::http::units;
    use unjw::wasm::archive_runtime::websocket_routes::Endpoint;
    let class = String::from_utf16(&units(caller, &class)?)?.replace('.', "/");
    let path = String::from_utf16(&units(caller, &path)?)?;
    let registry = &mut caller.data_mut().routing.deployment.websockets;
    let endpoint = Endpoint { class, path };
    let result = if annotated {
        registry.register_annotated(endpoint)
    } else {
        registry.register_config(endpoint)
    };
    result.map_err(|error| wasmtime::format_err!("{error:#}"))
}

fn startup_order(mut caller: Caller<'_, Host>, priorities: GuestArray) -> Result<i32> {
    wasmtime::ensure!(
        matches!(
            priorities.ty(&caller)?.element_type(),
            StorageType::ValType(ValType::I32)
        ),
        "Servlet startup priorities must be an int array"
    );
    let mut eager: Vec<_> = priorities
        .elems(&mut caller)?
        .enumerate()
        .filter_map(|(slot, value)| {
            let priority = value.unwrap_i32();
            (priority >= 0).then_some((priority, slot))
        })
        .collect();
    eager.sort_unstable();
    for (index, &(_, slot)) in eager.iter().enumerate() {
        priorities.set(&mut caller, index as u32, Val::I32(slot as i32))?;
    }
    Ok(eager.len() as i32)
}

// Registration slots index both the guest catalog and the host URL table.
// Only publish the next slot, so a guest cannot replace a descriptor entry.
fn register_servlet(mut caller: Caller<'_, Host>, slot: i32, name: GuestArray) -> Result<i32> {
    if !caller.data().starting {
        return Ok(abi::INITIALIZED);
    }
    let units = crate::runtime_cli::archive::http::units(&mut caller, &name)?;
    let Ok(name) = String::from_utf16(&units) else {
        return Ok(abi::INVALID);
    };
    let names = &mut caller.data_mut().routing.deployment.names;
    if slot as usize != names.len() || name.is_empty() || names.contains(&name) {
        return Ok(abi::INVALID);
    }
    names.push(name);
    Ok(abi::OK)
}

fn registration_mappings(
    mut caller: Caller<'_, Host>,
    operation: i32,
    slot: i32,
    input: GuestArray,
    text: Rooted<StructRef>,
    chars: GuestArray,
) -> Result<(i32, Option<GuestArray>)> {
    if slot < 0
        || matches!(operation, abi::READ | abi::ADD | abi::SET_SECURITY)
            && caller
                .data()
                .routing
                .deployment
                .names
                .get(slot as usize)
                .is_none()
    {
        return Ok((abi::INVALID, None));
    }
    let patterns = match operation {
        abi::READ => caller
            .data()
            .routing
            .deployment
            .routes
            .iter()
            .filter(|(owner, _)| *owner == slot)
            .map(|(_, pattern)| pattern.clone())
            .collect(),
        abi::READ_FILTER_SERVLET_NAMES | abi::READ_FILTER_URL_PATTERNS => caller
            .data()
            .routing
            .filter_mappings(slot, operation == abi::READ_FILTER_SERVLET_NAMES),
        abi::SET_SECURITY => {
            if !caller.data().starting {
                return Ok((abi::INITIALIZED, None));
            }
            let Some((policy, transport)) = security::decode(&mut caller, input)? else {
                return Ok((abi::INVALID, None));
            };
            let routing = &mut caller.data_mut().routing;
            routing
                .security
                .install(slot, policy, transport, &routing.deployment.routes)
                .map_err(|error| wasmtime::Error::msg(error.to_string()))?
        }
        abi::ADD => {
            let values: Vec<_> =
                crate::runtime_cli::archive::object::rooted_elems(&input, &mut caller)?;
            if values.is_empty() {
                return Ok((abi::INVALID, None));
            }
            let mut additions = Vec::with_capacity(values.len());
            for value in values {
                let Some(raw) = mapping_text(&mut caller, &value)? else {
                    return Ok((abi::INVALID, None));
                };
                let Some(decoded) = decode_pattern(&raw) else {
                    return Ok((abi::INVALID, None));
                };
                if !valid_url_pattern(&decoded) {
                    return Ok((abi::INVALID, None));
                }
                let decoded = decoded.into_owned();
                additions.push((raw, decoded));
            }
            if !caller.data().starting {
                return Ok((abi::INITIALIZED, None));
            }
            let conflicts = caller.data_mut().routing.add_mappings(slot, additions)?;
            if conflicts.is_empty() {
                return Ok((abi::OK, None));
            }
            conflicts
        }
        _ => return Ok((abi::INVALID, None)),
    };
    let array_type = input.ty(&caller)?;
    let string_type = text.ty(&caller)?;
    let array = ArrayRefPre::new(&mut caller, array_type);
    let allocator = PayloadAllocator::new(&mut caller, string_type);
    let values = text_values(&mut caller, &allocator, &array, &chars, &patterns)?;
    Ok((abi::OK, Some(values)))
}

fn add_filter_mapping(
    mut caller: Caller<'_, Host>,
    slot: i32,
    named: i32,
    after: i32,
    dispatchers: i32,
    input: GuestArray,
) -> Result<i32> {
    if slot < 0 || !(0..1 << DISPATCH_TYPES.len()).contains(&dispatchers) {
        return Ok(abi::INVALID);
    }
    let named = named != 0;
    let values: Vec<_> = crate::runtime_cli::archive::object::rooted_elems(&input, &mut caller)?;
    if values.is_empty() {
        return Ok(abi::INVALID);
    }
    let mut targets = Vec::with_capacity(values.len());
    for value in values {
        let Some(raw) = mapping_text(&mut caller, &value)? else {
            return Ok(abi::INVALID);
        };
        if named {
            targets.push(raw);
        } else {
            let Some(decoded) = decode_pattern(&raw) else {
                return Ok(abi::INVALID);
            };
            targets.push(decoded.into_owned());
        }
    }
    if let Some(wildcard) = targets.iter().position(|target| target == "*") {
        targets.swap(0, wildcard);
        targets.truncate(1);
    } else if !named && targets.iter().any(|pattern| !valid_url_pattern(pattern)) {
        return Ok(abi::INVALID);
    }
    if !caller.data().starting {
        return Ok(abi::INITIALIZED);
    }
    let dispatchers = if dispatchers == 0 {
        1 << DISPATCH_REQUEST
    } else {
        dispatchers as u8
    };
    let mappings = targets.into_iter().map(|target| FilterMapping {
        filter: slot,
        target: if !named {
            FilterTarget::Path(target)
        } else if target == "*" {
            FilterTarget::AnyServlet
        } else {
            FilterTarget::ServletName(target)
        },
        dispatchers,
    });
    let routing = &mut caller.data_mut().routing;
    if after != 0 {
        routing.deployment.filters.extend(mappings);
    } else {
        let count = mappings.len();
        let start = routing.before_filter_count;
        routing.deployment.filters.splice(start..start, mappings);
        routing.before_filter_count += count;
    }
    Ok(abi::OK)
}

impl Routing {
    fn filter_mappings(&self, slot: i32, named: bool) -> Vec<String> {
        self.deployment
            .filters
            .iter()
            .filter(|mapping| mapping.filter == slot)
            .filter_map(|mapping| match &mapping.target {
                FilterTarget::Path(pattern) if !named && pattern != "*" => Some(pattern),
                FilterTarget::Servlet(slot) if named => self.deployment.names.get(*slot as usize),
                FilterTarget::ServletName(name) if named => Some(name),
                _ => None,
            })
            .collect::<IndexSet<_>>()
            .into_iter()
            .cloned()
            .collect()
    }

    fn add_mappings(&mut self, slot: i32, additions: Vec<(String, String)>) -> Result<Vec<String>> {
        let owners: HashMap<_, _> = self
            .deployment
            .routes
            .iter()
            .map(|(owner, pattern)| (pattern.as_str(), *owner))
            .collect();
        let mut conflicts = IndexSet::new();
        let mut new_patterns = IndexSet::new();
        for (original, decoded) in additions {
            match owners.get(decoded.as_str()) {
                Some(&owner) if owner != slot => {
                    conflicts.insert(original);
                }
                Some(_) => {}
                None => {
                    new_patterns.insert(decoded);
                }
            }
        }
        if !conflicts.is_empty() {
            return Ok(conflicts.into_iter().collect());
        }

        let start = self.deployment.routes.len();
        wasmtime::ensure!(
            start.saturating_add(new_patterns.len()) <= i32::MAX as usize,
            "too many Servlet URL mappings"
        );
        // Registrations are confined to startup, before the connection
        // tasks receive a shared reference to this index.
        let paths = std::sync::Arc::get_mut(&mut self.paths)
            .ok_or_else(|| wasmtime::Error::msg("Servlet route index already published"))?;
        for (offset, pattern) in new_patterns.into_iter().enumerate() {
            let units: Vec<_> = pattern.encode_utf16().collect();
            paths.insert(pattern.as_bytes(), (start + offset) as i32);
            self.security.add_mapping(slot, &units);
            self.deployment.routes.push((slot, pattern));
            self.fixed_paths.push(Default::default());
        }
        Ok(Vec::new())
    }
}

fn mapping_text(caller: &mut Caller<'_, Host>, value: &Val) -> Result<Option<String>> {
    let Some(Some(value)) = value.anyref() else {
        return Ok(None);
    };
    let object = value.unwrap_rooted_struct(&mut *caller)?;
    let contents = object.payload_field(&mut *caller, 0)?;
    let Some(Some(contents)) = contents.anyref() else {
        return Ok(None);
    };
    let chars = contents.unwrap_rooted_array(&mut *caller)?;
    if !matches!(chars.ty(&*caller)?.element_type(), StorageType::I16) {
        return Ok(None);
    }
    let units = chars
        .elems(&mut *caller)?
        .map(|unit| unit.unwrap_i32() as u16)
        .collect::<Vec<_>>();
    Ok(String::from_utf16(&units).ok())
}

fn decode_pattern(input: &str) -> Option<Cow<'_, str>> {
    if !input.contains('%') {
        return Some(Cow::Borrowed(input));
    }
    let mut output = Vec::with_capacity(input.len());
    let mut bytes = input.bytes();
    while let Some(byte) = bytes.next() {
        let value = if byte == b'%' {
            let high = char::from(bytes.next()?).to_digit(16)? as u8;
            let low = char::from(bytes.next()?).to_digit(16)? as u8;
            (high << 4) | low
        } else {
            byte
        };
        output.push(value);
    }
    String::from_utf8(output).ok().map(Cow::Owned)
}
