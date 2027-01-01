//! Native JSON-P and JAXP document storage for compiled applications.

use crate::runtime_cli::MutexExt;
mod dom;
mod dtd_values;
mod external;
mod json;
mod output;
pub(super) use output::{StreamEncoder, decode_chars, encode_array};
mod property_xml;
mod rowset;
pub(super) use property_xml::preferences::{read_map, write_map};
mod sax;
mod stax;
mod validation;
mod validation_mappings;
mod xml_input;
pub(in crate::runtime_cli) use output::Encoding;

// Catalog input is borrowed from guest memory. Keep the Java decoder
// streaming instead of allocating a second copy of the entire document.
pub(super) fn xml_reader(bytes: &[u8]) -> Option<impl std::io::BufRead + '_> {
    let mut chunks = bytes.chunks(16384);
    xml_input::Input::new(xml_input::Mode::Sax, false, None, move || {
        Ok(chunks.next().unwrap_or_default().to_vec())
    })
    .ok()
    .map(std::io::BufReader::new)
}

pub(in crate::runtime_cli) use output::char_range;

use std::sync::{Arc, Mutex};

use unjw::wasm::archive_runtime::{self as abi, Import, document as doc};
use wasmtime::{Caller, ExternRef, Linker, Result, Rooted, StorageType, ensure, error::Context};

use self::{dom::Xml, json::Json};
use super::http::{GuestArray, char_array, string, units};
use crate::runtime_cli::http_io::bytes_array;

use crate::runtime_cli::archive::Handle;
type Input = Arc<Mutex<InputData>>;

enum InputData {
    Bytes(Vec<u8>),
    Chars(Vec<u16>),
}

impl InputData {
    fn append(
        &mut self,
        caller: &mut impl wasmtime::AsContextMut,
        array: &GuestArray,
        offset: i32,
        length: i32,
    ) -> Result<()> {
        match self {
            Self::Bytes(buffer) => array.with_i8_range(
                caller,
                u32::try_from(offset)?,
                usize::try_from(length)?,
                |bytes| {
                    buffer
                        .try_reserve(bytes.len())
                        .context("growing byte stream")?;
                    buffer.extend_from_slice(bytes);
                    Ok(())
                },
            )?,
            Self::Chars(buffer) => output::append_chars(caller, array, offset, length, buffer),
        }
    }
}

// Move the buffer out once and release its lock before invoking a parser.
fn take_input<T>(caller: &Caller<'_, T>, handle: &Handle) -> Result<InputData> {
    let mut buffer = data::<Input, _>(caller, handle)?.lock_unpoisoned();
    Ok(std::mem::replace(&mut *buffer, InputData::Bytes(Vec::new())))
}

pub(super) fn take_bytes<T>(caller: &Caller<'_, T>, handle: &Handle) -> Result<Vec<u8>> {
    let mut input = data::<Input, _>(caller, handle)?
        .lock_unpoisoned();
    match &mut *input {
        InputData::Bytes(bytes) => Ok(std::mem::take(bytes)),
        InputData::Chars(_) => wasmtime::bail!("binary stream buffer required"),
    }
}

pub(super) fn take_chars<T>(caller: &Caller<'_, T>, handle: &Handle) -> Result<Vec<u16>> {
    let mut input = data::<Input, _>(caller, handle)?
        .lock_unpoisoned();
    match &mut *input {
        InputData::Chars(chars) => Ok(std::mem::take(chars)),
        InputData::Bytes(_) => wasmtime::bail!("character stream buffer required"),
    }
}

enum Node {
    Json(Json),
    Xml(Xml),
    XmlChildren(dom::List),
}

pub(super) const fn services<T: 'static>() -> &'static [super::Service<T>] {
    &[
        service!(
            [
                PreferencesXmlLoad,
                PreferencesXmlStore,
                PropertyXmlLoad,
                PropertyXmlStore
            ],
            |l, _, _, _| property_xml::link(l)
        ),
        service!([RowSetXmlLoad, RowSetXmlStore], |l, _, _, _| rowset::link(
            l
        )),
        service!(
            [
                SaxNamespaceEdit,
                SaxNamespaceNew,
                SaxNamespaceQuery,
                SaxParse,
                SaxParseResolved
            ],
            |l, _, _, _| sax::link(l)
        ),
        service!(
            [
                StaxAdvance,
                StaxClose,
                StaxCopyText,
                StaxInt,
                StaxLocation,
                StaxOpen,
                StaxOutput,
                StaxPrefixes,
                StaxSnapshot,
                StaxText,
                StaxWrite
            ],
            |l, _, _, _| stax::link(l)
        ),
        service!(
            [
                XmlSchemaCheck,
                XmlSchemaDiagnostic,
                XmlSchemaDiagnosticId,
                XmlSchemaLocation,
                XmlSchemaRequest,
                XmlSchemaStage,
                XmlSchemaSystemId
            ],
            |l, _, _, _| validation::link(l)
        ),
        service!(
            [ValidationLiteral, ValidationMappings, ValidationQuote],
            |l, _, _, _| validation_mappings::link(l)
        ),
        service!(
            [
                DomAdopt,
                DomAttribute,
                DomCharacters,
                DomCompare,
                DomCopyNext,
                DomCopyStart,
                DomCreate,
                DomDerived,
                DomDocumentType,
                DomFeatures,
                DomHandle,
                DomIteratorAccept,
                DomIteratorNew,
                DomIteratorPosition,
                DomLsParse,
                DomMutate,
                DomNew,
                DomRangeAdjust,
                DomRangeBulk,
                DomRangeCompare,
                DomRangeEdit,
                DomRangeEditTracked,
                DomRangeMutate,
                DomRangeText,
                DomSelect,
                DomSet,
                DomText,
                XmlAssociatedStylesheet,
                XmlCopy,
                XmlDsigAlgorithm,
                XmlDsigApply,
                XmlDsigCachedNode,
                XmlDsigCount,
                XmlDsigId,
                XmlDsigInfo,
                XmlDsigIssuerSerial,
                XmlDsigKeyInfo,
                XmlDsigKeyItem,
                XmlDsigKeyName,
                XmlDsigKeyValue,
                XmlDsigMarshalKey,
                XmlDsigNew,
                XmlDsigPart,
                XmlDsigPgp,
                XmlDsigPublicKey,
                XmlDsigRead,
                XmlDsigReadKeyInfo,
                XmlDsigReference,
                XmlDsigRetrieval,
                XmlDsigRun,
                XmlDsigText,
                XmlDsigValue,
                XmlDsigX509Data,
                XmlFilterOmit,
                XmlMetadataGet,
                XmlMetadataSet,
                XmlOptionsGet,
                XmlOptionsNew,
                XmlOptionsSet,
                XmlOutputEncoding,
                XmlParseResolver,
                XmlSchemaCopy,
                XmlSchemaDerived,
                XmlSchemaEvent,
                XmlSchemaFlag,
                XmlSchemaItem,
                XmlSchemaMark,
                XmlSchemaStep,
                XmlSchemaText,
                XmlStandalone,
                XmlStylesheetClear,
                XmlStylesheetEvaluate,
                XmlStylesheetFinish,
                XmlStylesheetInstance,
                XmlStylesheetOptions,
                XmlStylesheetOutputMask,
                XmlStylesheetParameter,
                XmlStylesheetPrepare,
                XmlStylesheetRequest,
                XmlStylesheetSupply,
                XmlWrite,
                XPathArgument,
                XPathBound,
                XPathCompile,
                XPathEvaluate,
                XPathFrame,
                XPathNamespace,
                XPathReturn
            ],
            |l, _, _, _| dom::link(l)
        ),
        service!(
            [
                CharsetAliases,
                CharsetContains,
                CharsetEntry,
                JavaCharsetName,
                StreamBufferBytes,
                StreamWriterEncode,
                StreamWriterEncodeChecked,
                StreamWriterEncoding,
                StreamWriterFor,
                TextCharsetName,
                TextDecode,
                TextDecodeKnown,
                TextEncodeFor,
                TextEncodeKnown
            ],
            |l, r, _, _| output::link(l, r)
        ),
        service!(
            [
                JsonBuilderBuild,
                JsonBuilderNew,
                JsonBuilderUpdate,
                JsonGeneratorDrain,
                JsonGeneratorNew,
                JsonGeneratorPretty,
                JsonGeneratorStep,
                JsonMerge,
                JsonMergeRetained,
                JsonParserContext,
                JsonParserFeed,
                JsonParserKeyStrategy,
                JsonParserLocation,
                JsonParserModel,
                JsonParserModelNext,
                JsonParserNumber,
                JsonParserOpen,
                JsonParserStep,
                JsonParserText,
                JsonParserValue,
                JsonPatchApply,
                JsonPatchDiff,
                JsonPatchDiffRetained,
                JsonPatchRetainedApply,
                JsonPointerNew,
                JsonPointerRetainedApply,
                JsonQuote,
                JsonRetainedGet,
                JsonRetainedProject,
                JsonRetainedResolve,
                JsonValueNew
            ],
            |l, _, _, _| json::link(l)
        ),
        service!([XmlDatatype], |l, _, _, _| datatype(l)),
        service!([DocumentAppend, DocumentBuffer], |l, _, _, _| buffers(l)),
        service!([InputBufferTake], |l, _, _, _| take_buffer(l)),
        service!([XmlParseInput], |l, _, _, _| parse_xml(l)),
        service!([DocumentInt, DocumentNode, DocumentText], |l, _, _, _| {
            inspect_node(l)
        }),
        service!([DocumentNumber], |l, _, _, _| json_values(l)),
    ]
}

fn datatype<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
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

fn buffers<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::DocumentBuffer.name(),
        |mut caller: Caller<'_, T>, characters: i32| {
            let input = if characters == 0 {
                InputData::Bytes(Vec::new())
            } else {
                InputData::Chars(Vec::new())
            };
            ExternRef::new(&mut caller, Arc::new(Mutex::new(input)))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DocumentAppend.name(),
        |mut caller: Caller<'_, T>, buffer: Handle, array: GuestArray, length: i32| -> Result<()> {
            let storage = data::<Input, _>(&caller, &buffer)?.clone();
            storage
                .lock_unpoisoned()
                .append(&mut caller, &array, 0, length)
        },
    )?;
    Ok(())
}

fn take_buffer<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::InputBufferTake.name(),
        |mut caller: Caller<'_, T>, buffer: Handle, template: GuestArray| {
            let input = take_bytes(&caller, &buffer)?;
            bytes_array(&mut caller, &template, &input)
        },
    )?;
    Ok(())
}

fn parse_xml<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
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
                    output::Encoding::open(&label).and_then(|encoding| {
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

fn inspect_node<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::DocumentNode.name(),
        |mut caller: Caller<'_, T>, node: Handle, op: i32, name: Option<GuestArray>, index: i32| {
            let name = name.map(|name| string(&mut caller, &name)).transpose()?;
            let node = data::<Node, _>(&caller, &node)?.select(op, name.as_deref(), index);
            result(&mut caller, node)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DocumentText.name(),
        |mut caller: Caller<'_, T>,
         node: Handle,
         op: i32,
         name: Option<GuestArray>,
         chars: GuestArray| {
            let name = name.map(|name| string(&mut caller, &name)).transpose()?;
            match data::<Node, _>(&caller, &node)? {
                Node::Json(value) => json_text(value, op)
                    .map(|text| char_array(&mut caller, &chars, text.encode_utf16()))
                    .transpose(),
                Node::Xml(xml) => xml
                    .text(op, name.as_deref(), None)
                    .map(|text| char_array(&mut caller, &chars, text.into_iter()))
                    .transpose(),
                Node::XmlChildren(_) => Ok(None),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DocumentInt.name(),
        |caller: Caller<'_, T>, node: Handle, op: i32| Ok(data::<Node, _>(&caller, &node)?.int(op)),
    )?;
    Ok(())
}

fn json_values<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::DocumentNumber.name(),
        |caller: Caller<'_, T>, node: Handle, op: i32| {
            let Node::Json(value) = data::<Node, _>(&caller, &node)? else {
                wasmtime::bail!("expected a JSON number");
            };
            Ok(match value.number(op) {
                Some(bits) => (bits, 1i32),
                None => (0i64, 0i32),
            })
        },
    )?;
    Ok(())
}

fn data<'a, V: 'static, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a V> {
    crate::runtime_cli::archive::host_ref::<V, _>(caller, &handle, "invalid document reference")
}

fn result<T>(caller: &mut Caller<'_, T>, node: Option<Node>) -> Result<(i32, Option<Handle>)> {
    if let Some(node) = node {
        Ok((node.kind(), Some(ExternRef::new(caller, node)?)))
    } else {
        Ok((0, None))
    }
}

#[cfg(test)]
fn parse(bytes: impl Into<Vec<u8>>, kind: i32) -> Option<Node> {
    let bytes = bytes.into();
    match kind {
        doc::JSON => {
            let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
            sonic_rs::from_slice(bytes)
                .ok()
                .map(Json::Parsed)
                .map(Node::Json)
        }
        doc::XML | doc::XML_NAMESPACE_AWARE => {
            dom::parse_bytes(bytes, i32::from(kind == doc::XML_NAMESPACE_AWARE)).map(Node::Xml)
        }
        _ => None,
    }
}

impl Node {
    fn kind(&self) -> i32 {
        match self {
            Self::Json(value) => value.kind(),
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
            (Self::Json(value), doc::OBJECT_ENTRIES) => value.entries().map(Self::Json),
            (Self::Json(value), doc::MEMBER) => value.member(name?).map(Self::Json),
            (Self::Json(value), doc::ITEM) => {
                value.item(usize::try_from(index).ok()?).map(Self::Json)
            }
            (Self::Xml(xml), op) => xml.select(op, name, None),
            (Self::XmlChildren(list), doc::ITEM) => list.item(index),
            _ => None,
        }
    }

    fn int(&self, op: i32) -> i32 {
        match (self, op) {
            (Self::Json(_), doc::NODE_TYPE) => self.kind(),
            (Self::Json(value), doc::SIZE) => value.size() as i32,
            (Self::XmlChildren(list), doc::SIZE) => list.len(),
            (Self::Json(value), doc::INT_VALUE) => {
                value.number(doc::LONG_VALUE).unwrap_or(0) as i32
            }
            (Self::Json(value), doc::INTEGRAL) => i32::from(value.is_integral()),
            (Self::Xml(xml), op) => xml.int(op),
            _ => 0,
        }
    }
}

fn json_text(value: &Json, op: i32) -> Option<String> {
    match op {
        doc::STRING_VALUE => value.string().map(str::to_owned),
        doc::SERIALIZE => sonic_rs::to_string(value).ok(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stream_append_checks_ranges_and_preserves_raw_units() -> Result<()> {
        use wasmtime::{
            ArrayRef, ArrayRefPre, ArrayType, Config, Engine, FieldType, Mutability, Store,
        };

        let engine = Engine::new(Config::new().wasm_gc(true))?;
        let mut store = Store::new(&engine, ());
        let ty = ArrayType::new(&engine, FieldType::new(Mutability::Const, StorageType::I16));
        let pre = ArrayRefPre::new(&mut store, ty);
        let src = ArrayRef::new_from_i16_slice(&mut store, &pre, &[1, 0xd800, 0, 0xffff, 2])?;
        let mut chars = InputData::Chars(vec![42]);
        chars.append(&mut store, &src, 1, 3)?;
        chars.append(&mut store, &src, 5, 0)?;
        for (offset, length) in [(-1, 0), (0, -1), (4, 2), (i32::MAX, 1)] {
            assert!(chars.append(&mut store, &src, offset, length).is_err());
        }
        let InputData::Chars(units) = chars else {
            unreachable!()
        };
        assert_eq!(units, [42, 0xd800, 0, 0xffff]);

        let ty = ArrayType::new(&engine, FieldType::new(Mutability::Var, StorageType::I8));
        let pre = ArrayRefPre::new(&mut store, ty);
        let input = ArrayRef::new_from_i8_slice(&mut store, &pre, &[9, 255, 0, 1])?;
        let mut bytes = InputData::Bytes(vec![42]);
        bytes.append(&mut store, &input, 1, 2)?;
        assert!(bytes.append(&mut store, &input, 3, 2).is_err());
        assert!(bytes.append(&mut store, &src, 0, 1).is_err());
        let InputData::Bytes(bytes) = bytes else {
            unreachable!()
        };
        assert_eq!(bytes, [42, 255, 0]);
        Ok(())
    }

    fn text(node: &Node, op: i32) -> Option<String> {
        match node {
            Node::Json(value) => json_text(value, op),
            Node::Xml(xml) => xml
                .text(op, None, None)
                .map(|text| String::from_utf16(&text).unwrap()),
            _ => None,
        }
    }

    #[test]
    fn json_keeps_decimal_digits_and_resolves_object_members() {
        let object = parse(br#"{"v":1,"v":123456789123456789123456789.50}"#, doc::JSON).unwrap();
        assert_eq!(object.int(doc::SIZE), 1);
        let value = object.select(doc::MEMBER, Some("v"), 0).unwrap();
        assert_eq!(value.int(doc::INT_VALUE), 2_080_661_269);
        assert_eq!(value.int(doc::INTEGRAL), 0);
        assert_eq!(
            text(&value, doc::SERIALIZE).as_deref(),
            Some("123456789123456789123456789.50")
        );
        assert!(parse(br#"[1] [2]"#, doc::JSON).is_none());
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
