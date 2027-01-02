//! Public key material embedded in XML KeyInfo elements.

use openssl::{
    bn::{BigNum, BigNumContext},
    dsa::Dsa,
    ec::{EcGroup, EcKey, EcPoint, PointConversionForm},
    nid::Nid,
    pkey::{Id as KeyId, PKey, Public},
    rsa::Rsa,
    x509::{X509, X509Crl},
};

use super::*;

const NS11: &str = "http://www.w3.org/2009/xmldsig11#";

pub(super) struct KeyInfo {
    pub(super) id: Option<String>,
    pub(super) items: Vec<KeyItem>,
}

pub(super) struct Pgp {
    pub id: Option<Vec<u8>>,
    pub packet: Option<Vec<u8>>,
}
pub(super) struct Retrieval {
    pub uri: String,
    pub kind: Option<String>,
    pub transforms: Vec<String>,
}
pub(super) enum KeyItem {
    Pgp(Arc<Pgp>),
    Retrieval(Arc<Retrieval>),
    Value(PKey<Public>),
    Name(String),
    X509(Arc<X509Data>),
}

pub(super) struct X509Data(pub(super) Vec<X509Entry>);

pub(super) enum X509Entry {
    Certificate(X509),
    Crl(Arc<X509Crl>),
    Issuer(Arc<IssuerSerial>),
    Subject(String),
    SubjectKeyId(Vec<u8>),
}

pub(super) struct IssuerSerial {
    pub(super) issuer: String,
    pub(super) serial: unjw::java::numbers::BigInt,
}

pub(super) fn supported_key(key: &PKey<Public>) -> bool {
    match key.id() {
        KeyId::RSA => true,
        KeyId::EC => key
            .ec_key()
            .ok()
            .and_then(|key| key.group().curve_name())
            .and_then(curve_uri)
            .is_some(),
        KeyId::DSA => true,
        _ => false,
    }
}

fn curve_uri(curve: Nid) -> Option<&'static str> {
    Some(match curve {
        Nid::X9_62_PRIME256V1 => "urn:oid:1.2.840.10045.3.1.7",
        Nid::SECP384R1 => "urn:oid:1.3.132.0.34",
        Nid::SECP521R1 => "urn:oid:1.3.132.0.35",
        _ => return None,
    })
}

fn curve_by_uri(uri: &str) -> Option<Nid> {
    [Nid::X9_62_PRIME256V1, Nid::SECP384R1, Nid::SECP521R1]
        .into_iter()
        .find(|&curve| curve_uri(curve) == Some(uri))
}

fn binary_element(tree: &mut Tree, parent: Id, prefix: &str, name: &str, bytes: &[u8]) {
    let id = element(tree, Some(parent), prefix, name);
    tree.set_text(
        id,
        Some(base64::encode_block(bytes).encode_utf16().collect()),
        true,
    );
}

fn element11(tree: &mut Tree, parent: Id, local: &str) -> Id {
    let name = Name::namespaced(format!("dsig11:{local}").into(), Some(NS11.into()));
    let child = tree.add(Kind::Element(name, Vec::new()));
    tree.insert(parent, child, None);
    child
}

impl KeyInfo {
    pub(super) fn write(&self, tree: &mut Tree, signature: Id, prefix: &str) -> Option<()> {
        let info = element(tree, Some(signature), prefix, "KeyInfo");
        attribute(tree, info, "Id", self.id.as_deref());
        for item in &self.items {
            let key = match item {
                KeyItem::Pgp(data) => {
                    let node = element(tree, Some(info), prefix, "PGPData");
                    if let Some(id) = &data.id {
                        binary_element(tree, node, prefix, "PGPKeyID", id);
                    }
                    if let Some(packet) = &data.packet {
                        binary_element(tree, node, prefix, "PGPKeyPacket", packet);
                    }
                    continue;
                }
                KeyItem::Retrieval(data) => {
                    let node = element(tree, Some(info), prefix, "RetrievalMethod");
                    attribute(tree, node, "URI", Some(&data.uri));
                    attribute(tree, node, "Type", data.kind.as_deref());
                    if !data.transforms.is_empty() {
                        let list = element(tree, Some(node), prefix, "Transforms");
                        for uri in &data.transforms {
                            let item = element(tree, Some(list), prefix, "Transform");
                            attribute(tree, item, "Algorithm", Some(uri));
                        }
                    }
                    continue;
                }
                KeyItem::Value(key) => key,
                KeyItem::Name(name) => {
                    text_element(tree, info, prefix, "KeyName", name);
                    continue;
                }
                KeyItem::X509(data) => {
                    data.write(tree, info, prefix)?;
                    continue;
                }
            };
            let value = element(tree, Some(info), prefix, "KeyValue");
            match key.id() {
                KeyId::RSA => {
                    let rsa = key.rsa().ok()?;
                    let node = element(tree, Some(value), prefix, "RSAKeyValue");
                    binary_element(tree, node, prefix, "Modulus", &rsa.n().to_vec());
                    binary_element(tree, node, prefix, "Exponent", &rsa.e().to_vec());
                }
                KeyId::EC => {
                    let ec = key.ec_key().ok()?;
                    let uri = curve_uri(ec.group().curve_name()?)?;
                    let mut ctx = BigNumContext::new().ok()?;
                    let point = ec
                        .public_key()
                        .to_bytes(ec.group(), PointConversionForm::UNCOMPRESSED, &mut ctx)
                        .ok()?;
                    let node = element11(tree, value, "ECKeyValue");
                    tree.set_named_attribute(
                        node,
                        Name::namespaced("xmlns:dsig11".into(), Some(XMLNS_NS.into())),
                        Some(NS11.encode_utf16().collect()),
                        true,
                    );
                    let curve = element11(tree, node, "NamedCurve");
                    attribute(tree, curve, "URI", Some(uri));
                    let point_node = element11(tree, node, "PublicKey");
                    tree.set_text(
                        point_node,
                        Some(base64::encode_block(&point).encode_utf16().collect()),
                        true,
                    );
                }
                KeyId::DSA => {
                    let dsa = key.dsa().ok()?;
                    let node = element(tree, Some(value), prefix, "DSAKeyValue");
                    for (name, value) in [
                        ("P", dsa.p()),
                        ("Q", dsa.q()),
                        ("G", dsa.g()),
                        ("Y", dsa.pub_key()),
                    ] {
                        binary_element(tree, node, prefix, name, &value.to_vec());
                    }
                }
                _ => return None,
            }
        }
        Some(())
    }

    pub(super) fn read(tree: &Tree, node: Id) -> Option<Self> {
        let mut items = Vec::new();
        for value in elements(tree, node) {
            if is_dsig(tree, value, "KeyValue") {
                let mut children = elements(tree, value);
                let key = children.next()?;
                if children.next().is_some() {
                    return None;
                }
                items.push(KeyItem::Value(read_key(tree, key)?));
            } else if is_dsig(tree, value, "PGPData") {
                let mut pgp = Pgp {
                    id: None,
                    packet: None,
                };
                for item in elements(tree, value) {
                    if is_dsig(tree, item, "PGPKeyID") {
                        pgp.id = Some(binary(tree, item)?);
                    }
                    if is_dsig(tree, item, "PGPKeyPacket") {
                        pgp.packet = Some(binary(tree, item)?);
                    }
                }
                items.push(KeyItem::Pgp(Arc::new(pgp)));
            } else if is_dsig(tree, value, "RetrievalMethod") {
                let uri = find_attribute(tree, value, "URI")?;
                let kind = find_attribute(tree, value, "Type");
                let mut transforms = Vec::new();
                for list in elements(tree, value) {
                    if !is_dsig(tree, list, "Transforms") {
                        return None;
                    }
                    for item in elements(tree, list) {
                        transforms.push(method(tree, item, "Transform", ds::TRANSFORM_ALGORITHM)?);
                    }
                }
                items.push(KeyItem::Retrieval(Arc::new(Retrieval {
                    uri,
                    kind,
                    transforms,
                })));
            } else if is_dsig(tree, value, "KeyName") {
                items.push(KeyItem::Name(text(tree, value)?));
            } else if is_dsig(tree, value, "X509Data") {
                items.push(KeyItem::X509(Arc::new(X509Data::read(tree, value)?)));
            }
        }
        Some(Self {
            id: find_attribute(tree, node, "Id"),
            items,
        })
    }
}

fn text(tree: &Tree, node: Id) -> Option<String> {
    if elements(tree, node).next().is_some() {
        return None;
    }
    String::from_utf16(&tree.text(node)?).ok()
}

fn text_element(tree: &mut Tree, parent: Id, prefix: &str, name: &str, value: &str) {
    let id = element(tree, Some(parent), prefix, name);
    tree.set_text(id, Some(value.encode_utf16().collect()), true);
}

impl X509Data {
    fn write(&self, tree: &mut Tree, parent: Id, prefix: &str) -> Option<()> {
        let container = element(tree, Some(parent), prefix, "X509Data");
        for entry in &self.0 {
            match entry {
                X509Entry::Certificate(value) => {
                    binary_element(
                        tree,
                        container,
                        prefix,
                        "X509Certificate",
                        &value.to_der().ok()?,
                    );
                }
                X509Entry::Crl(value) => {
                    binary_element(tree, container, prefix, "X509CRL", &value.to_der().ok()?);
                }
                X509Entry::Issuer(value) => {
                    let id = element(tree, Some(container), prefix, "X509IssuerSerial");
                    text_element(tree, id, prefix, "X509IssuerName", &value.issuer);
                    text_element(
                        tree,
                        id,
                        prefix,
                        "X509SerialNumber",
                        &value.serial.to_string(),
                    );
                }
                X509Entry::Subject(value) => {
                    text_element(tree, container, prefix, "X509SubjectName", value)
                }
                X509Entry::SubjectKeyId(bytes) => {
                    binary_element(tree, container, prefix, "X509SKI", bytes)
                }
            }
        }
        Some(())
    }

    fn read(tree: &Tree, node: Id) -> Option<Self> {
        let mut items = Vec::new();
        for child in elements(tree, node) {
            if is_dsig(tree, child, "X509Certificate") {
                items.push(X509Entry::Certificate(
                    X509::from_der(&binary(tree, child)?).ok()?,
                ));
            } else if is_dsig(tree, child, "X509CRL") {
                items.push(X509Entry::Crl(Arc::new(
                    X509Crl::from_der(&binary(tree, child)?).ok()?,
                )));
            } else if is_dsig(tree, child, "X509SubjectName") {
                items.push(X509Entry::Subject(text(tree, child)?));
            } else if is_dsig(tree, child, "X509SKI") {
                items.push(X509Entry::SubjectKeyId(binary(tree, child)?));
            } else if is_dsig(tree, child, "X509IssuerSerial") {
                let mut children = elements(tree, child);
                let name = children.next()?;
                let number = children.next()?;
                if !is_dsig(tree, name, "X509IssuerName")
                    || !is_dsig(tree, number, "X509SerialNumber")
                    || children.next().is_some()
                {
                    return None;
                }
                let issuer = text(tree, name)?;
                let serial =
                    unjw::java::numbers::decimal(&text(tree, number)?)?;
                items.push(X509Entry::Issuer(Arc::new(IssuerSerial { issuer, serial })));
            }
        }
        Some(Self(items))
    }
}

fn is_dsig11(tree: &Tree, node: Id, local: &str) -> bool {
    matches!(&tree.nodes[node].kind, Kind::Element(name, _)
        if name.namespace.as_deref() == Some(NS11) && name.local() == Some(local))
}

fn read_key(tree: &Tree, node: Id) -> Option<PKey<Public>> {
    let mut components = elements(tree, node);
    let mut integer = |name| {
        let component = components.next()?;
        if !is_dsig(tree, component, name) {
            return None;
        }
        BigNum::from_slice(&binary(tree, component)?).ok()
    };
    if is_dsig(tree, node, "RSAKeyValue") {
        let rsa = Rsa::from_public_components(integer("Modulus")?, integer("Exponent")?).ok()?;
        if components.next().is_some() {
            return None;
        }
        PKey::from_rsa(rsa).ok()
    } else if is_dsig(tree, node, "DSAKeyValue") {
        let dsa =
            Dsa::from_public_components(integer("P")?, integer("Q")?, integer("G")?, integer("Y")?)
                .ok()?;
        PKey::from_dsa(dsa).ok()
    } else if is_dsig11(tree, node, "ECKeyValue") {
        let curve = components.next()?;
        let public = components.next()?;
        if !is_dsig11(tree, curve, "NamedCurve")
            || !is_dsig11(tree, public, "PublicKey")
            || components.next().is_some()
        {
            return None;
        }
        let uri = find_attribute(tree, curve, "URI")?;
        let group = EcGroup::from_curve_name(curve_by_uri(&uri)?).ok()?;
        let mut ctx = BigNumContext::new().ok()?;
        let key = EcPoint::from_bytes(&group, &binary(tree, public)?, &mut ctx).ok()?;
        let key = EcKey::from_public_key(&group, &key).ok()?;
        key.check_key().ok()?;
        PKey::from_ec_key(key).ok()
    } else {
        None
    }
}
