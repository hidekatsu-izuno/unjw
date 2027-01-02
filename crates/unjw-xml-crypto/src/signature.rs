//! XML Signature structures bound to the live JAXP DOM.

mod canonical;
mod imports;
mod keys;

use canonical::Canonical;
use keys::KeyInfo;
use unjw::wasm::archive_runtime::crypto as jca;
use unjw::wasm::archive_runtime::xml_signature as ds;
use unjw_crypto::{Digest, base64, equal_bytes};

use std::{collections::HashMap, sync::{Arc, Mutex}};
use unjw::wasm::archive_runtime::{self as abi, Import, document as doc};
use unjw_host_wasmtime::{GuestArray, Handle, char_array};
use wasmtime::{Caller, ExternRef, Linker, Result};
use unjw_xml::dom::{Id, Kind, Location, Name, Tree, Xml, XML_NS, XMLNS_NS, valid_name, xml};
use crate::xml_hash_name;

fn data<'a, V: 'static, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a V> {
    unjw_host_wasmtime::host_ref(caller, handle, "invalid XML signature handle")
}

#[cfg(test)]
fn parse(bytes: &[u8], aware: bool) -> Option<Xml> {
    unjw_xml::dom::parse_bytes(bytes.to_vec(), i32::from(aware))
}

pub use imports::link;

const NS: &str = "http://www.w3.org/2000/09/xmldsig#";
const ENVELOPED: &str = "http://www.w3.org/2000/09/xmldsig#enveloped-signature";

struct CachedInput {
    bytes: Vec<u8>,
    document: Option<Xml>,
    nodes: Vec<Xml>,
}

#[derive(Default)]
struct SigningInputs {
    ids: Vec<(String, Xml)>,
    applied: HashMap<usize, Vec<u8>>,
}

struct Digests {
    input: Option<CachedInput>,
    expected: Option<Vec<u8>>,
    calculated: Option<Vec<u8>>,
}

struct Reference {
    uri: Option<String>,
    digest: String,
    transforms: Vec<String>,
    reference_type: Option<String>,
    id: Option<String>,
    supplied_digest: Option<Vec<u8>>,
    values: Mutex<Digests>,
}

struct Info {
    canonical_bytes: Mutex<Option<Vec<u8>>>,
    canonical: String,
    method: String,
    references: Vec<Arc<Reference>>,
    id: Option<String>,
}

struct Signature {
    info: Arc<Info>,
    key_info: Option<Arc<KeyInfo>>,
    id: Option<String>,
    value_id: Option<String>,
    location: Mutex<Option<(Xml, Vec<u8>)>>,
}

type IdRegistry = Arc<Mutex<Vec<(String, Xml)>>>;

fn signature_algorithm(uri: &str) -> Option<&'static str> {
    Some(match uri {
        "http://www.w3.org/2001/04/xmldsig-more#rsa-sha256" => "SHA256withRSA",
        "http://www.w3.org/2001/04/xmldsig-more#rsa-sha384" => "SHA384withRSA",
        "http://www.w3.org/2001/04/xmldsig-more#rsa-sha512" => "SHA512withRSA",
        "http://www.w3.org/2001/04/xmldsig-more#ecdsa-sha256" => "SHA256withECDSAinP1363Format",
        "http://www.w3.org/2001/04/xmldsig-more#ecdsa-sha384" => "SHA384withECDSAinP1363Format",
        "http://www.w3.org/2001/04/xmldsig-more#ecdsa-sha512" => "SHA512withECDSAinP1363Format",
        "http://www.w3.org/2009/xmldsig11#dsa-sha256" => "SHA256withDSAinP1363Format",
        _ => return None,
    })
}

fn supported(kind: i32, algorithm: &str) -> bool {
    match kind {
        ds::SIGNATURE_ALGORITHM => signature_algorithm(algorithm).is_some(),
        ds::CANONICAL_ALGORITHM => Canonical::open(algorithm).is_some(),
        ds::TRANSFORM_ALGORITHM => algorithm == ENVELOPED || Canonical::open(algorithm).is_some(),
        _ => false,
    }
}

fn digest(uri: &str) -> Option<Digest> {
    let name = xml_hash_name(uri)?;
    if name == "SHA1" {
        return None;
    }
    Digest::open(jca::XML_DIGEST, uri, xml_hash_name).map(|(_, state)| state)
}

fn reference_hash(uri: &str, bytes: &[u8]) -> Option<Vec<u8>> {
    let mut state = digest(uri)?;
    if state.update(bytes) != jca::OK {
        return None;
    }
    match state.finish() {
        (jca::OK, hash) => hash,
        _ => None,
    }
}

fn dereference(
    tree: &Tree,
    at: &Location,
    uri: Option<&str>,
    ids: &[(String, Xml)],
) -> Option<(Id, bool)> {
    let uri = uri?;
    if uri.is_empty() {
        return Some((0, false));
    }
    if uri == "#xpointer(/)" {
        return Some((0, true));
    }
    let fragment = uri.strip_prefix('#')?;
    let (value, comments) = if let Some(path) = fragment
        .strip_prefix("xpointer(id(")
        .and_then(|part| part.strip_suffix("))"))
    {
        let delimiter = path.chars().next()?;
        if !matches!(delimiter, '\'' | '"') {
            return None;
        }
        (path.strip_prefix(delimiter)?.strip_suffix(delimiter)?, true)
    } else {
        (fragment, false)
    };
    if value.is_empty() {
        return None;
    }
    let registered = ids
        .iter()
        .filter(|(name, _)| name == value)
        .filter_map(|(_, node)| {
            let location = node.location();
            if Arc::ptr_eq(&at.tree, &location.tree)
                && node.at_location(&location, tree)
                && std::iter::successors(Some(location.id), |id| tree.entries()[*id].parent)
                    .any(|id| id == 0)
            {
                Some(location.id)
            } else {
                None
            }
        });
    let value: Vec<u16> = value.encode_utf16().collect();
    let marked = tree.descendants(0).filter(|&element| {
        tree.entries()[element].attributes().iter().any(|&id| {
            let attr = tree.attribute(id);
            (attr.id_registered
                || attr.name.namespace.as_deref() == Some(XML_NS)
                    && attr.name.local() == Some("id"))
                && tree.attribute_value(id) == value
        })
    });
    let mut matches = registered.chain(marked);
    let first = matches.next()?;
    matches
        .all(|candidate| candidate == first)
        .then_some((first, comments))
}

fn reference_digest(
    reference: &Reference,
    tree: &mut Tree,
    at: &Location,
    signature: Id,
    ids: &[(String, Xml)],
    cache: bool,
) -> Option<(Vec<u8>, Option<CachedInput>)> {
    let (target, comments) = dereference(tree, at, reference.uri.as_deref(), ids)?;
    let mut skip = None;
    let mut canonical = None;
    for transform in &reference.transforms {
        if canonical.is_some() {
            return None;
        }
        if transform == ENVELOPED {
            skip = Some(signature);
        } else {
            canonical = Some(Canonical::open(transform)?);
        }
    }
    let canonical = canonical.unwrap_or_else(Canonical::inclusive);
    let data = canonical.write(tree, target, skip, comments)?;
    let bytes = reference_hash(&reference.digest, &data)?;
    let input = cache.then(|| {
        // Dereferenced data precedes transforms. Keep the selected nodes
        // alive, including attributes, separately from the digest octets.
        let mut selected = Vec::new();
        for id in std::iter::once(target).chain(tree.descendants(target)) {
            let node = &tree.entries()[id];
            match node.kind {
                Kind::Document | Kind::Dtd(_) => continue,
                Kind::Characters(doc::XML_COMMENT, _) if !comments => continue,
                _ => {}
            }
            selected.extend_from_slice(node.attributes());
            selected.push(id);
        }
        CachedInput {
            bytes: data,
            document: Some(tree.handle(&at.tree, 0)),
            nodes: selected
                .into_iter()
                .map(|id| tree.handle(&at.tree, id))
                .collect(),
        }
    });
    Some((bytes, input))
}

fn element(tree: &mut Tree, parent: Option<Id>, prefix: &str, local: &str) -> Id {
    let qualified = if prefix.is_empty() {
        local.to_owned()
    } else {
        format!("{prefix}:{local}")
    };
    let name = Name::namespaced(qualified.into(), Some(NS.into()));
    let child = tree.add(Kind::Element(name, Vec::new()));
    if let Some(parent) = parent {
        tree.insert(parent, child, None);
    }
    child
}

fn attribute(tree: &mut Tree, element: Id, local: &str, value: Option<&str>) {
    if let Some(value) = value {
        tree.set_named_attribute(
            element,
            Name::namespaced(local.into(), None),
            Some(value.encode_utf16().collect()),
            true,
        );
    }
}

fn write_signature(signature: &Signature, tree: &mut Tree, prefix: &str) -> (Id, Id, Vec<Id>, Id) {
    let info = &signature.info;
    let root = element(tree, None, prefix, "Signature");
    let declaration = if prefix.is_empty() {
        "xmlns".to_owned()
    } else {
        format!("xmlns:{prefix}")
    };
    tree.set_named_attribute(
        root,
        Name::namespaced(declaration.into(), Some(XMLNS_NS.into())),
        Some(NS.encode_utf16().collect()),
        true,
    );
    attribute(tree, root, "Id", signature.id.as_deref());
    let signed_info = element(tree, Some(root), prefix, "SignedInfo");
    attribute(tree, signed_info, "Id", info.id.as_deref());
    let canonical = element(tree, Some(signed_info), prefix, "CanonicalizationMethod");
    attribute(tree, canonical, "Algorithm", Some(&info.canonical));
    let method = element(tree, Some(signed_info), prefix, "SignatureMethod");
    attribute(tree, method, "Algorithm", Some(&info.method));
    let mut values = Vec::with_capacity(info.references.len());
    for reference in &info.references {
        let node = element(tree, Some(signed_info), prefix, "Reference");
        attribute(tree, node, "Id", reference.id.as_deref());
        attribute(tree, node, "URI", reference.uri.as_deref());
        attribute(tree, node, "Type", reference.reference_type.as_deref());
        if !reference.transforms.is_empty() {
            let transforms = element(tree, Some(node), prefix, "Transforms");
            for algorithm in &reference.transforms {
                let transform = element(tree, Some(transforms), prefix, "Transform");
                attribute(tree, transform, "Algorithm", Some(algorithm));
            }
        }
        let digest = element(tree, Some(node), prefix, "DigestMethod");
        attribute(tree, digest, "Algorithm", Some(&reference.digest));
        values.push(element(tree, Some(node), prefix, "DigestValue"));
    }
    let value = element(tree, Some(root), prefix, "SignatureValue");
    attribute(tree, value, "Id", signature.value_id.as_deref());
    (root, signed_info, values, value)
}

impl Signature {
    fn sign(
        &self,
        parent: &Xml,
        next: Option<&Xml>,
        prefix: &str,
        key: &[u8],
        inputs: &SigningInputs,
        cache: bool,
        sign: crate::Sign,
    ) -> Option<()> {
        if !prefix.is_empty()
            && (!valid_name(prefix) || prefix.contains(':') || matches!(prefix, "xml" | "xmlns"))
        {
            return None;
        }
        let mut bound = self.location.lock().ok()?;
        parent.with_tree(|at, tree| {
            let before = if let Some(next) = next {
                let location = next.location();
                if !Arc::ptr_eq(&location.tree, &at.tree) || !next.at_location(&location, tree) {
                    return None;
                }
                Some(location.id)
            } else {
                None
            };
            let (root, info, digest_values, value) = write_signature(self, tree, prefix);
            let attempt = (|| {
                tree.mutate(at.id, doc::DOM_INSERT, root, before).ok()?;
                if let Some(key_info) = &self.key_info {
                    key_info.write(tree, root, prefix)?;
                }
                let mut results = Vec::with_capacity(self.info.references.len());
                for (index, (reference, node)) in
                    self.info.references.iter().zip(digest_values).enumerate()
                {
                    let (bytes, input) = if let Some(data) = inputs.applied.get(&index) {
                        let bytes = reference_hash(&reference.digest, data)?;
                        let input = cache.then(|| CachedInput {
                            bytes: data.clone(),
                            document: None,
                            nodes: Vec::new(),
                        });
                        (bytes, input)
                    } else if let Some(bytes) = &reference.supplied_digest {
                        (bytes.clone(), None)
                    } else {
                        reference_digest(reference, tree, at, root, &inputs.ids, cache)?
                    };
                    tree.set_text(
                        node,
                        Some(base64::encode_block(&bytes).encode_utf16().collect()),
                        true,
                    );
                    results.push((bytes, input));
                }
                let canonical =
                    Canonical::open(&self.info.canonical)?.write(tree, info, None, true)?;
                let signed = sign(signature_algorithm(&self.info.method)?, key, &canonical)?;
                tree.set_text(
                    value,
                    Some(base64::encode_block(&signed).encode_utf16().collect()),
                    true,
                );
                *self.info.canonical_bytes.lock().ok()? = Some(canonical);
                for (reference, (bytes, input)) in self.info.references.iter().zip(results) {
                    let mut values = reference.values.lock().ok()?;
                    values.expected = Some(bytes);
                    values.input = input;
                }
                *bound = Some((tree.handle(&at.tree, root), signed));
                Some(())
            })();
            if attempt.is_none() {
                tree.discard(root);
            }
            attempt
        })
    }

    fn verify(
        &self,
        node: &Xml,
        key: &[u8],
        ids: &[(String, Xml)],
        full: bool,
        cache: bool,
        verify: crate::Verify,
        check: keys::Validate,
    ) -> Option<bool> {
        let (bound, _) = self.location.lock().ok()?.clone()?;
        if !bound.same_node(node) {
            return None;
        }
        node.with_tree(|at, tree| {
            let parsed = read_signature(tree, at.id, check)?;
            let info = parsed.info;
            let canonical =
                Canonical::open(&info.canonical)?.write(tree, parsed.signed_info, None, true)?;
            let valid = verify(
                signature_algorithm(&info.method)?,
                key,
                &canonical,
                &parsed.value,
            )?;
            *self.info.canonical_bytes.lock().ok()? = Some(canonical);
            if !valid {
                return Some(false);
            }
            if full {
                for (index, reference) in info.references.iter().enumerate() {
                    let (computed, input) =
                        reference_digest(reference, tree, at, at.id, ids, cache)?;
                    let expected = reference.values.lock().ok()?.expected.clone()?;
                    if let Some(original) = self.info.references.get(index) {
                        let mut values = original.values.lock().ok()?;
                        values.calculated = Some(computed.clone());
                        values.input = input;
                    }
                    if !compare(&expected, &computed) {
                        return Some(false);
                    }
                }
            }
            Some(true)
        })
    }
}

fn compare(expected: &[u8], data: &[u8]) -> bool {
    expected.len() == data.len() && equal_bytes(expected, data)
}

fn is_dsig(tree: &Tree, id: Id, local: &str) -> bool {
    matches!(&tree.entries()[id].kind, Kind::Element(name, _)
        if name.namespace.as_deref() == Some(NS) && name.local() == Some(local))
}

fn find_attribute(tree: &Tree, id: Id, name: &str) -> Option<String> {
    let id = tree.find_attribute(id, name, None, true)?;
    String::from_utf16(&tree.attribute_value(id)).ok()
}

fn elements(tree: &Tree, parent: Id) -> impl Iterator<Item = Id> + '_ {
    tree.children(parent)
        .filter(|&id| matches!(tree.entries()[id].kind, Kind::Element(..)))
}

fn method(tree: &Tree, id: Id, local: &str, kind: i32) -> Option<String> {
    if !is_dsig(tree, id, local) || elements(tree, id).next().is_some() {
        return None;
    }
    let algorithm = find_attribute(tree, id, "Algorithm")?;
    supported(kind, &algorithm).then_some(algorithm)
}

fn binary(tree: &Tree, id: Id) -> Option<Vec<u8>> {
    if elements(tree, id).next().is_some() {
        return None;
    }
    let text = String::from_utf16(&tree.text(id)?).ok()?;
    let clean: String = text
        .chars()
        .filter(|ch| !matches!(ch, ' ' | '\t' | '\r' | '\n'))
        .collect();
    base64::decode_block(&clean).ok()
}

fn read_reference(tree: &Tree, id: Id) -> Option<Arc<Reference>> {
    if !is_dsig(tree, id, "Reference") {
        return None;
    }
    let mut children = elements(tree, id);
    let mut transforms = Vec::new();
    let mut digest_id = children.next()?;
    if is_dsig(tree, digest_id, "Transforms") {
        for transform in elements(tree, digest_id) {
            transforms.push(method(
                tree,
                transform,
                "Transform",
                ds::TRANSFORM_ALGORITHM,
            )?);
        }
        digest_id = children.next()?;
    }
    if !is_dsig(tree, digest_id, "DigestMethod") || elements(tree, digest_id).next().is_some() {
        return None;
    }
    let name = find_attribute(tree, digest_id, "Algorithm")?;
    digest(&name)?;
    let expected = children.next()?;
    if !is_dsig(tree, expected, "DigestValue") || children.next().is_some() {
        return None;
    }
    Some(Arc::new(Reference {
        uri: find_attribute(tree, id, "URI"),
        digest: name,
        transforms,
        reference_type: find_attribute(tree, id, "Type"),
        id: find_attribute(tree, id, "Id"),
        supplied_digest: None,
        values: Mutex::new(Digests {
            input: None,
            expected: Some(binary(tree, expected)?),
            calculated: None,
        }),
    }))
}

struct ReadSignature {
    info: Arc<Info>,
    signed_info: Id,
    id: Option<String>,
    value_id: Option<String>,
    value: Vec<u8>,
    key_info: Option<Arc<KeyInfo>>,
}

fn read_signature(tree: &Tree, id: Id, check: keys::Validate) -> Option<ReadSignature> {
    if !is_dsig(tree, id, "Signature") {
        return None;
    }
    let mut children = elements(tree, id);
    let signed_info = children.next()?;
    let value = children.next()?;
    if !is_dsig(tree, signed_info, "SignedInfo") || !is_dsig(tree, value, "SignatureValue") {
        return None;
    }
    let mut parts = elements(tree, signed_info);
    let canonical = method(
        tree,
        parts.next()?,
        "CanonicalizationMethod",
        ds::CANONICAL_ALGORITHM,
    )?;
    let method = method(
        tree,
        parts.next()?,
        "SignatureMethod",
        ds::SIGNATURE_ALGORITHM,
    )?;
    let references: Vec<_> = parts
        .map(|id| read_reference(tree, id))
        .collect::<Option<_>>()?;
    if references.is_empty() {
        return None;
    }
    let info = Arc::new(Info {
        canonical_bytes: Mutex::new(None),
        canonical,
        method,
        references,
        id: find_attribute(tree, signed_info, "Id"),
    });
    let key_info = match children.next() {
        Some(id) if is_dsig(tree, id, "KeyInfo") => Some(Arc::new(KeyInfo::read(tree, id, check)?)),
        _ => None,
    };
    Some(ReadSignature {
        info,
        signed_info,
        key_info,
        id: find_attribute(tree, id, "Id"),
        value_id: find_attribute(tree, value, "Id"),
        value: binary(tree, value)?,
    })
}

#[cfg(test)]
mod tests {
    #[cfg(not(any(windows, target_os = "macos")))]
    use openssl::{pkey::PKey, rsa::Rsa};
    #[cfg(any(windows, target_os = "macos"))]
    use unjw_crypto::java_keys::{sign as test_sign, verify as test_verify};

    use super::*;

    #[test]
    fn reference_uses_native_digest_and_rejects_sha1() {
        let uri = "http://www.w3.org/2001/04/xmlenc#sha256";
        let bytes = reference_hash(uri, b"abc").unwrap();
        assert_eq!(
            base64::encode_block(&bytes),
            "ungWv48Bz+pBQUDeXa4iI7ADYaOWF3qctBD/YfIAFa0="
        );
        assert!(reference_hash("http://www.w3.org/2000/09/xmldsig#sha1", b"abc").is_none());
    }

    fn signature(uri: &str) -> Signature {
        let reference = Arc::new(Reference {
            uri: Some(uri.to_owned()),
            digest: "http://www.w3.org/2001/04/xmlenc#sha256".to_owned(),
            transforms: vec![ENVELOPED.to_owned()],
            reference_type: None,
            id: None,
            supplied_digest: None,
            values: Mutex::new(Digests {
                input: None,
                expected: None,
                calculated: None,
            }),
        });
        Signature {
            info: Arc::new(Info {
                canonical_bytes: Mutex::new(None),
                canonical: canonical::INCLUSIVE.to_owned(),
                method: "http://www.w3.org/2001/04/xmldsig-more#rsa-sha256".to_owned(),
                references: vec![reference],
                id: None,
            }),
            key_info: None,
            id: None,
            value_id: None,
            location: Mutex::new(None),
        }
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    fn test_sign(_: &str, key: &[u8], data: &[u8]) -> Option<Vec<u8>> {
        let key = PKey::private_key_from_pkcs8(key).ok()?;
        openssl::sign::Signer::new(openssl::hash::MessageDigest::sha256(), &key)
            .ok()?
            .sign_oneshot_to_vec(data)
            .ok()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    fn test_verify(_: &str, key: &[u8], data: &[u8], signature: &[u8]) -> Option<bool> {
        let key = PKey::public_key_from_der(key).ok()?;
        openssl::sign::Verifier::new(openssl::hash::MessageDigest::sha256(), &key)
            .ok()?
            .verify_oneshot(signature, data)
            .ok()
    }
    #[test]
    fn enveloped_signature_rejects_changed_referenced_data() {
        let document = parse(b"<root><target>original</target></root>", true).unwrap();
        let (root, target) = document.with_tree(|at, tree| {
            let root = tree.root(0).unwrap();
            (tree.handle(&at.tree, root), tree.entries()[root].first.unwrap())
        });
        let signature = signature("");
        #[cfg(not(any(windows, target_os = "macos")))]
        let (private, public) = {
            let key = PKey::from_rsa(Rsa::generate(2048).unwrap()).unwrap();
            (
                key.private_key_to_pkcs8().unwrap(),
                key.public_key_to_der().unwrap(),
            )
        };
        #[cfg(any(windows, target_os = "macos"))]
        let (private, public) = {
            use unjw_crypto::java_keys::Kind::Rsa;
            let key = unjw_crypto::rsa::generate(2048).unwrap();
            (
                Rsa.pkcs8(&key.private).unwrap(),
                Rsa.spki(&key.public).unwrap(),
            )
        };
        signature
            .sign(
                &root,
                None,
                "ds",
                &private,
                &SigningInputs::default(),
                false,
                test_sign,
            )
            .unwrap();
        let node = signature
            .location
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .0
            .clone();
        assert_eq!(
            signature.verify(
                &node,
                &public,
                &[],
                true,
                false,
                test_verify,
                keys::Validate(|_| false, |_| false)
            ),
            Some(true)
        );

        root.with_tree(|_, tree| {
            tree.set_text(target, Some("modified".encode_utf16().collect()), true);
        });
        assert_eq!(
            signature.verify(
                &node,
                &public,
                &[],
                false,
                false,
                test_verify,
                keys::Validate(|_| false, |_| false)
            ),
            Some(true)
        );
        assert_eq!(
            signature.verify(
                &node,
                &public,
                &[],
                true,
                false,
                test_verify,
                keys::Validate(|_| false, |_| false)
            ),
            Some(false)
        );
    }

    #[test]
    fn failed_signing_does_not_attach_a_signature_and_duplicate_ids_are_ambiguous() {
        let document = parse(
            br#"<root><a xml:id="duplicate"/><b xml:id="duplicate"/></root>"#,
            true,
        )
        .unwrap();
        let root = document.with_tree(|at, tree| {
            let root = tree.root(0).unwrap();
            assert!(dereference(tree, at, Some("#duplicate"), &[]).is_none());
            tree.handle(&at.tree, root)
        });
        let signature = signature("#duplicate");
        assert_eq!(
            signature.sign(
                &root,
                None,
                "",
                b"unused key",
                &SigningInputs::default(),
                false,
                test_sign
            ),
            None
        );
        root.with_tree(|at, tree| assert_eq!(tree.children(at.id).count(), 2));
    }
}
