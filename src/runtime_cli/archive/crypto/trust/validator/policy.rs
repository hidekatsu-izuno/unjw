//! Read certificate policy information from OpenSSL's validated policy tree.

use std::{collections::HashMap, ptr::NonNull};

use super::super::principal;
use super::*;

mod expected;

const ANY: &str = "2.5.29.32.0";

struct PolicyTree(Vec<PolicyNode>);

#[derive(Clone)]
struct PolicyNode {
    parent: i32,
    depth: i32,
    critical: bool,
    identifier: String,
    qualifiers: Vec<Vec<u8>>,
    expected: Vec<String>,
}

struct NativeTree(NonNull<c_void>);

impl Drop for NativeTree {
    fn drop(&mut self) {
        // SAFETY: this is an owning pointer from X509_policy_check.
        unsafe { X509_policy_tree_free(self.0.as_ptr()) }
    }
}

unsafe extern "C" {
    fn X509_policy_tree_level_count(tree: *const c_void) -> i32;
    fn X509_policy_tree_get0_level(tree: *const c_void, depth: i32) -> *mut c_void;
    fn X509_policy_level_node_count(level: *mut c_void) -> i32;
    fn X509_policy_level_get0_node(level: *const c_void, index: i32) -> *mut c_void;
    fn X509_policy_node_get0_policy(node: *const c_void) -> *const ffi::ASN1_OBJECT;
    fn X509_policy_node_get0_parent(node: *const c_void) -> *const c_void;
    fn X509_policy_node_get0_qualifiers(node: *const c_void) -> *const ffi::OPENSSL_STACK;
    fn i2d_POLICYQUALINFO(info: *const c_void, output: *mut *mut u8) -> i32;
}

impl PolicyTree {
    fn read(path: &[X509], flags: u32) -> std::result::Result<Option<Self>, ErrorStack> {
        let Some(anchor) = path.last() else {
            return Ok(None);
        };
        let mut certificates = Stack::new()?;
        for certificate in path.iter().chain(std::iter::once(anchor)) {
            certificates.push(certificate.clone())?;
        }
        let mut tree = null_mut();
        let mut explicit = 0;
        // SAFETY: X509_policy_check borrows the certificate list and returns an owned tree.
        // It skips the final placeholder, so every supplied path item is checked.
        let result = unsafe {
            X509_policy_check(
                &mut tree,
                &mut explicit,
                certificates.as_ptr(),
                null_mut(),
                flags,
            )
        };
        let tree = NonNull::new(tree).map(NativeTree);
        if result == -2 {
            return Ok(None);
        }
        if result != 1 {
            return Err(ErrorStack::get());
        }
        let Some(tree) = tree else { return Ok(None) };
        let nodes = tree.nodes(path, flags)?;
        Ok((nodes.len() > 1).then_some(Self(nodes)))
    }
}

impl NativeTree {
    fn nodes(&self, path: &[X509], flags: u32) -> std::result::Result<Vec<PolicyNode>, ErrorStack> {
        let mut nodes = Vec::new();
        let mut indices = HashMap::new();
        // SAFETY: the owning tree and all certificates live until conversion completes.
        unsafe {
            for depth in 0..X509_policy_tree_level_count(self.0.as_ptr()) {
                let level = X509_policy_tree_get0_level(self.0.as_ptr(), depth);
                let critical = path
                    .len()
                    .checked_sub(depth as usize)
                    .and_then(|index| path.get(index))
                    .is_some_and(policy_is_critical);
                let mappings = if depth > 0
                    && (depth as usize) < path.len()
                    && flags & ffi::X509_V_FLAG_INHIBIT_MAP as u32 == 0
                {
                    policy_mappings(&path[path.len() - depth as usize])
                } else {
                    HashMap::new()
                };
                for index in 0..X509_policy_level_node_count(level) {
                    let node = X509_policy_level_get0_node(level, index);
                    let parent = X509_policy_node_get0_parent(node);
                    let parent = *indices.get(&parent).unwrap_or(&-1);
                    if depth != 0 && parent < 0 {
                        return Err(ErrorStack::get());
                    }
                    let object = NonNull::new(X509_policy_node_get0_policy(node).cast_mut())
                        .ok_or_else(ErrorStack::get)?;
                    let identifier = principal::numeric_oid(
                        openssl::asn1::Asn1ObjectRef::from_ptr(object.as_ptr()),
                    )
                    .map_err(|_| ErrorStack::get())?;
                    let expected = mappings
                        .get(&identifier)
                        .cloned()
                        .unwrap_or_else(|| vec![identifier.clone()]);
                    let qualifiers = encode_qualifiers(X509_policy_node_get0_qualifiers(node))?;
                    indices.insert(node.cast_const(), nodes.len() as i32);
                    nodes.push(PolicyNode {
                        parent,
                        depth,
                        critical,
                        identifier,
                        qualifiers,
                        expected,
                    });
                }
            }
        }
        Ok(nodes)
    }
}

fn policy_is_critical(cert: &X509) -> bool {
    // SAFETY: the extension pointer is borrowed from the live certificate.
    unsafe {
        let index = ffi::X509_get_ext_by_NID(cert.as_ptr(), Nid::CERTIFICATE_POLICIES.as_raw(), -1);
        index >= 0 && ffi::X509_EXTENSION_get_critical(ffi::X509_get_ext(cert.as_ptr(), index)) != 0
    }
}

/// # Safety
/// A non-null stack must belong to a live policy tree and contain only valid
/// POLICYQUALINFO objects that remain unchanged during both encoding passes.
unsafe fn encode_qualifiers(
    stack: *const ffi::OPENSSL_STACK,
) -> std::result::Result<Vec<Vec<u8>>, ErrorStack> {
    if stack.is_null() {
        return Ok(Vec::new());
    }
    let mut qualifiers = Vec::new();
    // SAFETY: the registered qualifier stack belongs to the live policy tree.
    unsafe {
        for index in 0..ffi::OPENSSL_sk_num(stack) {
            let value = ffi::OPENSSL_sk_value(stack, index);
            let length = i2d_POLICYQUALINFO(value, null_mut());
            if length <= 0 {
                return Err(ErrorStack::get());
            }
            let mut bytes = vec![0; length as usize];
            let mut output = bytes.as_mut_ptr();
            if i2d_POLICYQUALINFO(value, &mut output) != length {
                return Err(ErrorStack::get());
            }
            qualifiers.push(bytes);
        }
    }
    Ok(qualifiers)
}

impl PolicyTree {
    fn description(&self, root: usize) -> String {
        use std::fmt::Write as _;
        let mut children = vec![Vec::new(); self.0.len()];
        for (index, node) in self.0.iter().enumerate().skip(1) {
            children[node.parent as usize].push(index);
        }
        let mut text = String::new();
        let mut remaining = vec![root];
        while let Some(index) = remaining.pop() {
            let node = &self.0[index];
            if index == 0 {
                text.push_str("anyPolicy  ROOT\n");
            } else {
                let label = if node.identifier == ANY {
                    "anyPolicy"
                } else {
                    &node.identifier
                };
                let expected = node
                    .expected
                    .iter()
                    .map(|id| if id == ANY { "anyPolicy" } else { id.as_str() })
                    .collect::<Vec<_>>()
                    .join(" ");
                let _ = writeln!(
                    text,
                    "{}{}  CRIT: {}  EP: {}  ({})",
                    "  ".repeat(node.depth as usize),
                    label,
                    node.critical,
                    expected,
                    node.depth,
                );
            }
            remaining.extend(children[index].iter().rev());
        }
        text
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    use crate::runtime_cli::archive::http::char_array;

    linker.func_wrap(
        abi::MODULE,
        Import::CertificatePolicyTreeOptions.name(),
        |mut caller: Caller<'_, T>, path: GuestArray, requested: GuestArray, flags: i32| {
            let initial = super::super::super::strings(&mut caller, &requested)?;
            let initial: Vec<_> = initial.into_iter().flatten().collect();
            build_guest(&mut caller, &path, &initial, flags)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificatePolicyNode.name(),
        read_node::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificatePolicyExpected.name(),
        expected::read::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificatePolicyQualifier.name(),
        |mut caller: Caller<'_, T>,
         encoded: GuestArray,
         chars: GuestArray|
         -> Result<(Option<GuestArray>, Option<GuestArray>)> {
            let length = encoded.len(&caller)? as i32;
            let bytes =
                crate::runtime_cli::archive::crypto::read_bytes(&mut caller, &encoded, 0, length)?;
            let Some((identifier, qualifier)) = parse_qualifier(&bytes) else {
                return Ok((None, None));
            };
            let id = char_array(&mut caller, &chars, identifier.encode_utf16())?;
            let qualifier = if qualifier.is_empty() {
                None
            } else {
                Some(crate::runtime_cli::http_io::bytes_array(
                    &mut caller,
                    &encoded,
                    qualifier,
                )?)
            };
            Ok((Some(id), qualifier))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificatePolicyText.name(),
        |mut caller: Caller<'_, T>, state: Handle, index: i32, template: GuestArray| {
            let tree = super::super::object::<PolicyTree, _>(&caller, &state)?;
            wasmtime::ensure!(
                (0..tree.0.len() as i32).contains(&index),
                "invalid policy node index"
            );
            let text = tree.description(index as usize);
            char_array(&mut caller, &template, text.encode_utf16())
        },
    )?;
    Ok(())
}

fn read_node<T>(
    mut caller: Caller<'_, T>,
    state: Handle,
    index: i32,
    chars: GuestArray,
    bytes: GuestArray,
    qualifiers: GuestArray,
) -> Result<(i32, i32, i32, GuestArray, GuestArray)> {
    use crate::runtime_cli::{archive::http::char_array, http_io::bytes_array};
    use wasmtime::{ArrayRef, ArrayRefPre, Val};

    let (parent, depth, critical, identifier, encoded) = {
        let tree = super::super::object::<PolicyTree, _>(&caller, &state)?;
        wasmtime::ensure!(
            (0..tree.0.len() as i32).contains(&index),
            "invalid policy node index"
        );
        let node = &tree.0[index as usize];
        (
            node.parent,
            node.depth,
            i32::from(node.critical),
            node.identifier.clone(),
            node.qualifiers.clone(),
        )
    };
    let ty = qualifiers.ty(&caller)?;
    let allocator = ArrayRefPre::new(&mut caller, ty);
    let values = encoded
        .iter()
        .map(|qualifier| {
            let info = bytes_array(&mut caller, &bytes, qualifier)?;
            Ok(Val::AnyRef(Some(info.to_anyref().into())))
        })
        .collect::<Result<Vec<_>>>()?;
    let qualifiers = ArrayRef::new_fixed(&mut caller, &allocator, &values)?;
    let identifier = char_array(&mut caller, &chars, identifier.encode_utf16())?;
    Ok((parent, depth, critical, identifier, qualifiers))
}

fn parse_qualifier(mut bytes: &[u8]) -> Option<(String, &[u8])> {
    let (tag, mut value) = cert_path::next_element(&mut bytes)?;
    if tag != 0x30 || !bytes.is_empty() {
        return None;
    }
    Some((parse_oid(&mut value)?, value))
}

fn parse_oid(value: &mut &[u8]) -> Option<String> {
    let oid = *value;
    let (tag, _) = cert_path::next_element(value)?;
    if tag != 6 {
        return None;
    }
    let length = oid.len() - value.len();
    principal::der_oid(&oid[..length])
}

fn build_guest<T>(
    caller: &mut Caller<'_, T>,
    path: &GuestArray,
    initial: &[String],
    flags: i32,
) -> Result<(i32, i32, i32, Option<Handle>)> {
    let mut chain = Vec::new();
    for index in 0..path.len(&*caller)? {
        let Some(cert) = certificate(caller, path, index)? else {
            return Ok((status::UNSPECIFIED, index as i32, 0, None));
        };
        chain.push(cert);
    }
    let explicit = flags & status::POLICY_EXPLICIT != 0;
    let mut native = 0;
    for (flag, native_flag) in [
        (status::POLICY_INHIBIT_MAPPING, ffi::X509_V_FLAG_INHIBIT_MAP),
        (status::POLICY_INHIBIT_ANY, ffi::X509_V_FLAG_INHIBIT_ANY),
    ] {
        if flags & flag != 0 {
            native |= native_flag as u32;
        }
    }
    let tree = match PolicyTree::read(&chain, native) {
        Ok(tree) => tree,
        Err(_) => return Ok((status::INVALID_POLICY, -1, 0, None)),
    };
    if flags & status::POLICY_REJECT_QUALIFIERS != 0 {
        let critical_qualifier = tree.as_ref().and_then(|tree| {
            tree.0
                .iter()
                .find(|node| node.critical && node.identifier != ANY && !node.qualifiers.is_empty())
        });
        if let Some(node) = critical_qualifier {
            return Ok((
                status::INVALID_POLICY_QUALIFIER,
                chain.len() as i32 - node.depth,
                0,
                None,
            ));
        }
    }
    if let Some(tree) = tree.and_then(|tree| tree.select(initial)) {
        Ok((
            status::OK,
            -1,
            tree.0.len() as i32,
            Some(ExternRef::new(caller, tree)?),
        ))
    } else if explicit {
        Ok((
            status::INVALID_POLICY,
            required_policy_index(&chain, initial, native),
            0,
            None,
        ))
    } else {
        Ok((status::OK, -1, 0, None))
    }
}

impl PolicyTree {
    fn select(mut self, initial: &[String]) -> Option<Self> {
        if initial.is_empty() || initial.iter().any(|policy| policy == ANY) {
            return Some(self);
        }
        let depth = self.0.last()?.depth;
        let mut additional = Vec::new();
        for (index, node) in self.0.iter().enumerate().skip(1) {
            if node.depth == depth && self.first_policy(index).is_none() {
                for identifier in initial {
                    let mut copy = node.clone();
                    copy.identifier.clone_from(identifier);
                    copy.expected = vec![identifier.clone()];
                    additional.push(copy);
                }
            }
        }
        self.0.extend(additional);
        let mut keep = vec![false; self.0.len()];
        for (index, node) in self.0.iter().enumerate().skip(1) {
            let selected = self
                .first_policy(index)
                .is_some_and(|policy| initial.iter().any(|requested| requested == policy));
            if node.depth != depth || !selected {
                continue;
            }
            let mut index = index;
            while !keep[index] {
                keep[index] = true;
                let parent = self.0[index].parent;
                if parent < 0 {
                    break;
                }
                index = parent as usize;
            }
        }
        if !keep[0] {
            return None;
        }
        let mut remap = vec![-1; keep.len()];
        let mut selected = Vec::new();
        for (index, mut node) in self.0.into_iter().enumerate() {
            if keep[index] {
                remap[index] = selected.len() as i32;
                if node.parent >= 0 {
                    node.parent = remap[node.parent as usize];
                }
                selected.push(node);
            }
        }
        Some(Self(selected))
    }

    fn first_policy(&self, mut index: usize) -> Option<&str> {
        let mut selected = None;
        while index != 0 {
            let node = &self.0[index];
            if node.identifier != ANY {
                selected = Some(node.identifier.as_str());
            }
            index = node.parent as usize;
        }
        selected
    }
}

fn policy_mappings(cert: &X509) -> HashMap<String, Vec<String>> {
    let mut mappings = HashMap::<String, Vec<String>>::new();
    // SAFETY: the data is borrowed from the extension in the live certificate.
    let mut encoded = unsafe {
        let index = ffi::X509_get_ext_by_NID(cert.as_ptr(), ffi::NID_policy_mappings, -1);
        if index < 0 {
            return mappings;
        }
        let extension = ffi::X509_get_ext(cert.as_ptr(), index);
        let octets = ffi::X509_EXTENSION_get_data(extension);
        let length = ffi::ASN1_STRING_length(octets.cast());
        if length <= 0 {
            return mappings;
        }
        std::slice::from_raw_parts(ffi::ASN1_STRING_get0_data(octets.cast()), length as usize)
    };
    let Some((0x30, mut body)) = cert_path::next_element(&mut encoded) else {
        return mappings;
    };
    while let Some((0x30, mut mapping)) = cert_path::next_element(&mut body) {
        let Some(source) = parse_oid(&mut mapping) else {
            continue;
        };
        let Some(target) = parse_oid(&mut mapping) else {
            continue;
        };
        let expected = mappings.entry(source).or_default();
        if !expected.contains(&target) {
            expected.push(target);
        }
    }
    mappings
}

fn required_policy_index(chain: &[X509], initial: &[String], flags: u32) -> i32 {
    for index in (0..chain.len()).rev() {
        let Some(tree) = PolicyTree::read(&chain[index..], flags)
            .ok()
            .flatten()
            .and_then(|tree| tree.select(initial))
        else {
            return index as i32;
        };
        if index != 0 && flags & ffi::X509_V_FLAG_INHIBIT_MAP as u32 != 0 {
            let mappings = policy_mappings(&chain[index]);
            let depth = (chain.len() - index) as i32;
            if !tree
                .0
                .iter()
                .any(|node| node.depth == depth && !mappings.contains_key(&node.identifier))
            {
                return index as i32;
            }
        }
    }
    0
}
