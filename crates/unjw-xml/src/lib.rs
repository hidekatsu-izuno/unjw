//! JAXP, DOM, SAX, StAX and XML properties host operations.
use dom::Xml;
use unjw::java::encoding::Encoding;
use unjw_host_wasmtime::{
    Document, DocumentHandle, GuestArray, Handle, Input, InputData, char_array, char_range,
    document, string, take_bytes, take_input, units,
};
mod property_xml;
pub use property_xml::link as link_property_xml;
mod sax;
pub use sax::link as link_sax;
mod stax;
pub use stax::link as link_stax;
mod validation;
pub use validation::link as link_validation;
mod validation_mappings;
pub use validation_mappings::link as link_validation_mappings;
mod dom;
pub use dom::link as link_dom;
mod dtd_values;
mod external;
mod xml_input;
pub use property_xml::preferences::{read_map, write_map};

pub type Sign = fn(&str, &[u8], &[u8]) -> Option<Vec<u8>>;
pub type Verify = fn(&str, &[u8], &[u8], &[u8]) -> Option<bool>;
pub type Collator = fn(i32) -> wasmtime::Result<&'static unjw::java::collation::Data>;
#[derive(Clone)]
pub enum XmlKey {
    Rsa(Vec<u8>, Vec<u8>),
    Ec(&'static str, Vec<u8>),
    Dsa([Vec<u8>; 4]),
}
#[derive(Clone)]
pub enum XmlCertificate {
    Certificate(Arc<[u8]>),
    Crl(Arc<[u8]>),
}
pub struct KeyCodec<T: 'static> {
    pub decode: fn(&[u8]) -> Option<XmlKey>,
    pub validate: fn(&XmlKey) -> bool,
    pub validate_certificate: fn(&XmlCertificate) -> bool,
    pub public_key: fn(&mut Caller<'_, T>, &XmlKey) -> Result<Handle>,
    pub certificate: fn(&mut Caller<'_, T>, &XmlCertificate) -> Result<Handle>,
    pub from_handle: fn(&Caller<'_, T>, &Handle) -> Result<Option<XmlCertificate>>,
}
// Only the function pointers are copied. The Wasmtime store state T need
// not be Clone or Copy when sharing the codec between DOM registrars.
impl<T> Copy for KeyCodec<T> {}
impl<T> Clone for KeyCodec<T> {
    fn clone(&self) -> Self {
        *self
    }
}

pub struct DomServices<T: 'static> {
    pub decimal_locale: fn(&mut Caller<'_, T>, &unjw_host_wasmtime::Object) -> Result<[String; 4]>,
    pub collator: Collator,
    pub validate_dn: fn(&str) -> bool,
    pub keys: KeyCodec<T>,
    pub sign: Sign,
    pub verify: Verify,
}
// Catalog input is borrowed from guest memory. Keep the Java decoder
// streaming instead of allocating a second copy of the entire document.
pub fn xml_reader(bytes: &[u8]) -> Option<impl std::io::BufRead + '_> {
    let mut chunks = bytes.chunks(16384);
    xml_input::Input::new(xml_input::Mode::Sax, false, None, move || {
        Ok(chunks.next().unwrap_or_default().to_vec())
    })
    .ok()
    .map(std::io::BufReader::new)
}

use std::sync::{Arc, Mutex};

use unjw::wasm::archive_runtime::{self as abi, Import, document as doc};
use wasmtime::{Caller, ExternRef, Linker, Result, error::Context};

enum Node {
    Xml(Xml),
    XmlChildren(dom::List),
}

pub fn datatype<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDatatype.name(),
        |mut caller: Caller<'_, T>,
         template: GuestArray,
         op: i32,
         a: GuestArray,
         b: GuestArray,
         arg: i64| {
            let a = string(&mut caller, &a)?;
            let b = string(&mut caller, &b)?;
            let (value, status) = unjw::wasm::xml_datatype_host(op, &a, &b, arg);
            Ok((
                value
                    .map(|s| char_array(&mut caller, &template, s.encode_utf16()))
                    .transpose()?,
                status,
            ))
        },
    )?;
    Ok(())
}

pub fn parse_xml<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::XmlParseInput.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         flags: i32,
         charset: Option<GuestArray>,
         uri: Option<GuestArray>| {
            let uri = uri.map(|uri| string(&mut caller, &uri)).transpose()?;
            let charset = charset
                .map(|charset| string(&mut caller, &charset))
                .transpose()?;
            let input = take_input(&caller, &handle)?;
            let xml = match (input, charset) {
                (InputData::Bytes(bytes), Some(label)) => {
                    Encoding::open(&label).and_then(|encoding| {
                        let xml = dom::parse_text(&encoding.decode(&bytes), flags)?;
                        xml.from_input_encoding(label);
                        Some(xml)
                    })
                }
                (InputData::Bytes(bytes), None) => dom::parse_bytes(bytes, flags),
                (InputData::Chars(chars), _) => String::from_utf16(&chars)
                    .ok()
                    .and_then(|text| dom::parse_text(&text, flags)),
            };
            let node = xml.map(|xml| {
                xml.set_document_uri(uri);
                Node::Xml(xml)
            });
            result(&mut caller, node)
        },
    )?;
    Ok(())
}

fn data<'a, V: 'static, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a V> {
    unjw_host_wasmtime::host_ref::<V, _>(caller, &handle, "invalid document reference")
}

fn result<T>(caller: &mut Caller<'_, T>, node: Option<Node>) -> Result<(i32, Option<Handle>)> {
    if let Some(node) = node {
        Ok((node.kind(), Some(ExternRef::new(caller, document(node))?)))
    } else {
        Ok((0, None))
    }
}

#[cfg(test)]
fn parse(bytes: impl Into<Vec<u8>>, kind: i32) -> Option<Node> {
    let bytes = bytes.into();
    match kind {
        doc::XML | doc::XML_NAMESPACE_AWARE => {
            dom::parse_bytes(bytes, i32::from(kind == doc::XML_NAMESPACE_AWARE)).map(Node::Xml)
        }
        _ => None,
    }
}

impl Node {
    fn kind(&self) -> i32 {
        match self {
            Self::Xml(xml) => match xml.kind() {
                doc::DOCUMENT => doc::DOCUMENT,
                doc::ELEMENT => doc::ELEMENT,
                _ => doc::NODE,
            },
            Self::XmlChildren(_) => doc::NODE_LIST,
        }
    }

    fn select(&self, op: i32, name: Option<&str>, index: i32) -> Option<Self> {
        match (self, op) {
            (Self::Xml(xml), op) => xml.select(op, name, None),
            (Self::XmlChildren(list), doc::ITEM) => list.item(index),
            _ => None,
        }
    }

    fn int(&self, op: i32) -> i32 {
        match (self, op) {
            (Self::XmlChildren(list), doc::SIZE) => list.len(),
            (Self::Xml(xml), op) => xml.int(op),
            _ => 0,
        }
    }
}

impl Document for Node {
    fn kind(&self) -> i32 {
        self.kind()
    }
    fn int(&self, op: i32) -> i32 {
        self.int(op)
    }
    fn select(&self, op: i32, name: Option<&str>, index: i32) -> Option<DocumentHandle> {
        self.select(op, name, index).map(document)
    }
    fn text(&self, op: i32, name: Option<&str>) -> Option<Vec<u16>> {
        match self {
            Self::Xml(xml) => xml.text(op, name, None),
            Self::XmlChildren(_) => None,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn text(node: &Node, op: i32) -> Option<String> {
        match node {
            Node::Xml(xml) => xml
                .text(op, None, None)
                .map(|text| String::from_utf16(&text).unwrap()),
            _ => None,
        }
    }

    #[test]
    fn xml_keeps_namespace_bindings_and_ignores_comment_text() {
        let xml = b"<p:root xmlns:p='urn:demo'><p:item>A&amp;B</p:item><!--skip--></p:root>";
        let document = parse(xml, doc::XML_NAMESPACE_AWARE).unwrap();
        let root = document.select(doc::ROOT, None, 0).unwrap();
        assert_eq!(text(&root, doc::NAME).as_deref(), Some("p:root"));
        assert_eq!(text(&root, doc::LOCAL_NAME).as_deref(), Some("root"));
        assert_eq!(text(&root, doc::NAMESPACE).as_deref(), Some("urn:demo"));
        assert_eq!(text(&root, doc::TEXT).as_deref(), Some("A&B"));
        assert_eq!(
            root.select(doc::ELEMENTS, Some("p:item"), 0)
                .unwrap()
                .int(doc::SIZE),
            1
        );
        assert!(parse(b"<root></other>", doc::XML).is_none());
    }
}

pub fn xml_hash_name(uri: &str) -> Option<&'static str> {
    Some(match uri {
        "http://www.w3.org/2000/09/xmldsig#sha1" => "SHA1",
        "http://www.w3.org/2001/04/xmldsig-more#sha224" => "SHA224",
        "http://www.w3.org/2001/04/xmlenc#sha256" => "SHA256",
        "http://www.w3.org/2001/04/xmldsig-more#sha384" => "SHA384",
        "http://www.w3.org/2001/04/xmlenc#sha512" => "SHA512",
        "http://www.w3.org/2001/04/xmlenc#ripemd160" => "RIPEMD160",
        "http://www.w3.org/2007/05/xmldsig-more#sha3-224" => "SHA3-224",
        "http://www.w3.org/2007/05/xmldsig-more#sha3-256" => "SHA3-256",
        "http://www.w3.org/2007/05/xmldsig-more#sha3-384" => "SHA3-384",
        "http://www.w3.org/2007/05/xmldsig-more#sha3-512" => "SHA3-512",
        _ => return None,
    })
}
