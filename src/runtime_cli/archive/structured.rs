//! Common document imports and stream buffers.
mod output;
mod validation_mappings;
pub(in crate::runtime_cli) use output::Encoding;
pub(super) use output::{StreamEncoder, decode_chars, encode_array, encode_string};
use std::sync::{Arc, Mutex};
use unjw_host_wasmtime::char_range;
use unjw_host_wasmtime::{
    DocumentHandle, GuestArray, Handle, Input, InputData, MutexExt, bytes_array, char_array, string,
};
pub(super) use unjw_host_wasmtime::{take_bytes, take_chars};
pub(super) use unjw_xml::{read_map, write_map, xml_reader};

use unjw::wasm::archive_runtime::{self as abi, Import};
use wasmtime::{Caller, ExternRef, Linker, Result, ensure};

pub(super) const fn services<T: 'static>() -> &'static [super::Service<T>] {
    &[
        service!(
            [
                PreferencesXmlLoad,
                PreferencesXmlStore,
                PropertyXmlLoad,
                PropertyXmlStore
            ],
            |l, _, _, _| unjw_xml::link_property_xml(l)
        ),
        service!([RowSetXmlLoad, RowSetXmlStore], |l, _, _, _| {
            unjw_jdbc::link_rowset(l)
        }),
        service!(
            [
                SaxNamespaceEdit,
                SaxNamespaceNew,
                SaxNamespaceQuery,
                SaxParse,
                SaxParseResolved
            ],
            |l, _, _, _| unjw_xml::link_sax(l)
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
            |l, _, _, _| unjw_xml::link_stax(l)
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
            |l, _, _, _| unjw_xml::link_validation(l)
        ),
        service!(
            [ValidationLiteral, ValidationMappings, ValidationQuote],
            |l, _, _, _| validation_mappings::link(l)
        ),
        service!(
            [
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
                XmlDsigX509Data
            ],
            |l, _, _, _| unjw_xml_crypto::link(
                l,
                super::crypto::validate_dn,
                super::crypto::signature::sign_xml,
                super::crypto::signature::verify_xml,
                super::crypto::signature::xml_keys::codec(),
            )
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
            |l, _, _, _| unjw_xml::link_dom(
                l,
                unjw_xml::DomServices {
                    decimal_locale: super::locale::decimal_locale,
                    collator: super::collator::data,
                }
            )
        ),
        service!(
            [StreamBufferBytes, StreamWriterEncoding, StreamWriterFor],
            |l, r, _, _| output::link_streams(l, r)
        ),
        service!(
            [StreamWriterEncode, StreamWriterEncodeChecked],
            |l, r, _, _| output::link_write(l, r)
        ),
        service!(
            [
                CharsetAliases,
                CharsetContains,
                CharsetEntry,
                JavaCharsetName,
                TextCharsetName
            ],
            |l, r, _, _| output::link_charsets(l, r)
        ),
        service!([TextEncodeFor, TextEncodeKnown], |l, r, _, _| {
            output::link_encode(l, r)
        }),
        service!([TextDecode, TextDecodeKnown], |l, r, _, _| {
            output::link_decode(l, r)
        }),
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
            |l, _, _, _| unjw_json::link(l, super::big_decimal::json_number, |bits, legacy| {
                if legacy {
                    abi::legacy_floating_text(bits, true)
                } else {
                    abi::floating_text(bits, true)
                }
            })
        ),
        service!([XmlDatatype], |l, _, _, _| unjw_xml::datatype(l, unjw::wasm::xml_datatype_host)),
        service!([DocumentAppend, DocumentBuffer], |l, _, _, _| buffers(l)),
        service!([InputBufferTake], |l, _, _, _| take_buffer(l)),
        service!([XmlParseInput], |l, _, _, _| unjw_xml::parse_xml(l)),
        service!([DocumentInt, DocumentNode, DocumentText], |l, _, _, _| {
            inspect_node(l)
        }),
        service!([DocumentNumber], |l, _, _, _| unjw_json::link_number(l)),
    ]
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

fn inspect_node<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::DocumentNode.name(),
        |mut caller: Caller<'_, T>, node: Handle, op: i32, name: Option<GuestArray>, index: i32| {
            let name = name.map(|name| string(&mut caller, &name)).transpose()?;
            let node =
                data::<DocumentHandle, _>(&caller, &node)?.select(op, name.as_deref(), index);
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
            data::<DocumentHandle, _>(&caller, &node)?
                .text(op, name.as_deref())
                .map(|text| char_array(&mut caller, &chars, text.into_iter()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DocumentInt.name(),
        |caller: Caller<'_, T>, node: Handle, op: i32| {
            Ok(data::<DocumentHandle, _>(&caller, &node)?.int(op))
        },
    )?;
    Ok(())
}

fn data<'a, V: 'static, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a V> {
    crate::runtime_cli::archive::host_ref::<V, _>(caller, &handle, "invalid document reference")
}

fn result<T>(
    caller: &mut Caller<'_, T>,
    node: Option<DocumentHandle>,
) -> Result<(i32, Option<Handle>)> {
    if let Some(node) = node {
        Ok((node.kind(), Some(ExternRef::new(caller, node)?)))
    } else {
        Ok((0, None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stream_append_checks_ranges_and_preserves_raw_units() -> Result<()> {
        use wasmtime::{
            ArrayRef, ArrayRefPre, ArrayType, Config, Engine, FieldType, Mutability, StorageType,
            Store,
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
}
