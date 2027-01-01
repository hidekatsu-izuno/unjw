//! Java network interface objects built from the native interface table.

use std::net::SocketAddr;

use unjw::wasm::archive_runtime::{Import, MODULE, network_interface as abi};
use wasmtime::{Caller, Linker, Result, Rooted, StructRef, Val, error::Context};

use super::{GuestArray, array, string_storage, inet_address, payload, string, struct_like, structure};
use crate::runtime_cli::{
    archive::{Runtime, object::Payload as _},
    http_io::bytes_array,
    network::interfaces::{self, Binding, Interface, PropertyValue},
};

const NULL: Val = Val::AnyRef(None);

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::NetworkInterfaceSnapshot.name(),
        move |mut caller: Caller<'_, T>,
              mode: i32,
              index: i32,
              input: Option<GuestArray>,
              characters: GuestArray,
              octets: GuestArray,
              interfaces: GuestArray,
              bindings: GuestArray,
              addresses: GuestArray,
              interface: Rooted<StructRef>,
              binding: Rooted<StructRef>,
              text: Rooted<StructRef>,
              v4: Rooted<StructRef>,
              v6: Rooted<StructRef>| {
            let (ipv4_only, _) = inet_address::preferences(runtime(caller.data_mut()));
            let Ok(mut records) = interfaces::records(ipv4_only) else {
                return Ok(None);
            };
            if cfg!(any(target_os = "linux", target_os = "android")) {
                records.reverse();
                for record in &mut records {
                    record.addresses.reverse();
                }
            }
            let parents: Vec<_> = records
                .iter()
                .map(|entry| interfaces::parent_position(&records, &entry.name))
                .collect();
            let selection = match mode {
                abi::ALL => records
                    .iter()
                    .enumerate()
                    .filter_map(|(i, _)| parents[i].is_none().then_some(i))
                    .collect(),
                abi::NAME_QUERY => {
                    let name = string(&mut caller, &input.context("missing interface name")?)?;
                    records
                        .iter()
                        .position(|entry| entry.name == name)
                        .into_iter()
                        .collect()
                }
                abi::INDEX_QUERY => records
                    .iter()
                    .enumerate()
                    .position(|(i, entry)| {
                        parents[i].is_none() && index != 0 && entry.index == index as u32
                    })
                    .into_iter()
                    .collect(),
                abi::ADDRESS_QUERY => {
                    let input = input.context("missing interface address")?;
                    let length = input.len(&caller)? as i32;
                    let bytes = payload(&mut caller, &input, 0, length)?;
                    let address = inet_address::from_octets(&bytes, index as u32);
                    records
                        .iter()
                        .enumerate()
                        .position(|(i, entry)| {
                            parents[i].is_none()
                                && address.is_some_and(|address| matches_address(entry, address))
                        })
                        .into_iter()
                        .collect()
                }
                _ => wasmtime::bail!("invalid network interface query"),
            };
            let templates = Templates {
                characters,
                octets,
                interfaces,
                bindings,
                addresses,
                interface,
                binding,
                text,
                v4,
                v6,
            };
            snapshot(&mut caller, &records, &parents, selection, &templates).map(Some)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::NetworkInterfaceProperty.name(),
        |mut caller: Caller<'_, T>,
         name: GuestArray,
         index: i32,
         kind: i32,
         template: GuestArray| {
            let name = string(&mut caller, &name)?;
            Ok(match interfaces::property(Some(&name), index, kind) {
                Ok(PropertyValue::Number(number)) => (number, None),
                Ok(PropertyValue::Bytes(address)) if address.is_empty() => (0, None),
                Ok(PropertyValue::Bytes(address)) => {
                    (0, Some(bytes_array(&mut caller, &template, &address)?))
                }
                Err(_) => (-1, None),
            })
        },
    )?;
    Ok(())
}

struct Templates {
    characters: GuestArray,
    octets: GuestArray,
    interfaces: GuestArray,
    bindings: GuestArray,
    addresses: GuestArray,
    interface: Rooted<StructRef>,
    binding: Rooted<StructRef>,
    text: Rooted<StructRef>,
    v4: Rooted<StructRef>,
    v6: Rooted<StructRef>,
}

fn matches_address(interface: &Interface, requested: SocketAddr) -> bool {
    interface
        .addresses
        .iter()
        .any(|binding| match (requested, binding.address) {
            (SocketAddr::V4(left), SocketAddr::V4(right)) => left.ip() == right.ip(),
            (SocketAddr::V6(left), SocketAddr::V6(right)) => {
                left.ip() == right.ip()
                    && (left.scope_id() == 0
                        || left.scope_id() == scoped_id(interface, right.scope_id()))
            }
            _ => false,
        })
}

fn scoped_id(interface: &Interface, scope: u32) -> u32 {
    if scope == 0 { interface.index } else { scope }
}

fn snapshot<T>(
    caller: &mut Caller<'_, T>,
    records: &[Interface],
    parents: &[Option<usize>],
    selection: Vec<usize>,
    templates: &Templates,
) -> Result<GuestArray> {
    if selection.is_empty() {
        return array(caller, &templates.interfaces, &[]);
    }
    let mut nodes = Vec::with_capacity(records.len());
    for (index, record) in records.iter().enumerate() {
        let name = java_string(caller, templates, record.name.encode_utf16())?;
        let display = if let Some(display) = &record.display_name {
            java_string(caller, templates, display.iter().copied())?
        } else if cfg!(unix) {
            name.clone()
        } else {
            NULL
        };
        let fields = [
            name,
            display,
            Val::I32(record.index as i32),
            NULL,
            NULL,
            NULL,
            NULL,
            Val::I32(i32::from(parents[index].is_some())),
        ];
        nodes.push(struct_like(caller, &templates.interface, &fields)?);
    }
    for (index, (node, record)) in nodes.iter().zip(records).enumerate() {
        let mut addresses = Vec::with_capacity(record.addresses.len());
        let mut bindings = Vec::with_capacity(record.addresses.len());
        for binding in &record.addresses {
            let bound = address(caller, templates, record, node, binding)?;
            let broadcast = match binding.broadcast {
                Some(broadcast) => v4(caller, templates, broadcast.octets())?,
                None => NULL,
            };
            let value = struct_like(
                caller,
                &templates.binding,
                &[
                    bound.clone(),
                    broadcast,
                    Val::I32(i32::from(binding.prefix)),
                ],
            )?;
            addresses.push(bound);
            bindings.push(structure(value));
        }
        let children: Vec<_> = parents
            .iter()
            .enumerate()
            .filter(|(_, parent)| **parent == Some(index))
            .map(|(child, _)| structure(nodes[child].clone()))
            .collect();
        for (field, template, values) in [
            (abi::ADDRESSES, &templates.addresses, addresses),
            (abi::BINDINGS, &templates.bindings, bindings),
            (abi::CHILDREN, &templates.interfaces, children),
        ] {
            let values = array(&mut *caller, template, &values)?;
            node.set_payload_field(
                &mut *caller,
                field as usize,
                Val::AnyRef(Some(values.to_anyref().into())),
            )?;
        }
        if let Some(parent) = parents[index] {
            node.set_payload_field(
                &mut *caller,
                abi::PARENT as usize,
                structure(nodes[parent].clone()),
            )?;
        }
    }
    let selected: Vec<_> = selection
        .into_iter()
        .map(|index| structure(nodes[index].clone()))
        .collect();
    array(caller, &templates.interfaces, &selected)
}

fn java_string<T>(
    caller: &mut Caller<'_, T>,
    templates: &Templates,
    units: impl Iterator<Item = u16>,
) -> Result<Val> {
    let characters = string_storage(&mut *caller, &templates.characters, units)?;
    struct_like(
        caller,
        &templates.text,
        &[Val::AnyRef(Some(characters.to_anyref().into()))],
    )
    .map(structure)
}

fn address<T>(
    caller: &mut Caller<'_, T>,
    templates: &Templates,
    interface: &Interface,
    node: &Rooted<StructRef>,
    binding: &Binding,
) -> Result<Val> {
    match binding.address {
        SocketAddr::V4(address) => v4(caller, templates, address.ip().octets()),
        SocketAddr::V6(address) => {
            let octets = bytes_array(&mut *caller, &templates.octets, &address.ip().octets())?;
            struct_like(
                caller,
                &templates.v6,
                &[
                    Val::AnyRef(Some(octets.to_anyref().into())),
                    NULL,
                    Val::I32(scoped_id(interface, address.scope_id()) as i32),
                    NULL,
                    structure(node.clone()),
                    Val::I32(0),
                ],
            )
            .map(structure)
        }
    }
}

fn v4<T>(caller: &mut Caller<'_, T>, templates: &Templates, address: [u8; 4]) -> Result<Val> {
    let octets = bytes_array(&mut *caller, &templates.octets, &address)?;
    struct_like(
        caller,
        &templates.v4,
        &[
            Val::AnyRef(Some(octets.to_anyref().into())),
            NULL,
            Val::I32(0),
            NULL,
        ],
    )
    .map(structure)
}
