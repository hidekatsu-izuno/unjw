//! Java archive bindings for the DOM signature model.

use unjw_host_wasmtime::MutexExt;
use unjw_host_wasmtime::object::RootedGcExt as _;
use unjw_host_wasmtime::object::{Payload as _, PayloadType as _};

use super::keys::{IssuerSerial, KeyItem, Pgp, Retrieval, X509Data, X509Entry};
use super::*;

use crate::{XmlCertificate, XmlKey};
use unjw_host_wasmtime::{GuestBytes, bytes_array, string};
use wasmtime::{StorageType, Val, error::Context};

fn string_argument<T>(
    caller: &mut Caller<'_, T>,
    value: Option<GuestArray>,
) -> Result<Option<String>> {
    value.map(|value| string(caller, &value)).transpose()
}

fn bytes<T>(caller: &mut Caller<'_, T>, value: &GuestArray) -> Result<Vec<u8>> {
    let data = GuestBytes::new(&*caller, value, 0, value.len(&*caller)? as i32)?;
    let mut result = vec![0; data.len()];
    data.copy_to(caller, 0, &mut result)?;
    Ok(result)
}

fn lookup<'a, V: 'static, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<Option<&'a V>> {
    Ok(unjw_host_wasmtime::host_ref_opt::<V, _>(caller, &handle)?)
}

fn signing_inputs<T>(
    caller: &Caller<'_, T>,
    registered: Option<&Handle>,
) -> Result<Arc<Mutex<SigningInputs>>> {
    let mut inputs = SigningInputs::default();
    if let Some(handle) = registered {
        if let Some(prepared) = lookup::<Arc<Mutex<SigningInputs>>, _>(caller, handle)? {
            return Ok(prepared.clone());
        }
        inputs.ids = data::<IdRegistry, _>(caller, handle)?
            .lock_unpoisoned()
            .clone();
    }
    Ok(Arc::new(Mutex::new(inputs)))
}

fn algorithms<T>(
    caller: &mut Caller<'_, T>,
    array: Option<GuestArray>,
) -> Result<Option<Vec<String>>> {
    let Some(array) = array else {
        return Ok(Some(Vec::new()));
    };
    let mut algorithms = Vec::new();
    for index in 0..array.len(&*caller)? {
        let field = array.get(&mut *caller, index)?;
        let Some(item) = field.anyref().flatten() else {
            return Ok(None);
        };
        let Some(item) = item.rooted_struct(&mut *caller)? else {
            return Ok(None);
        };
        if item.ty(&*caller)?.payload_fields().len() == 0 {
            return Ok(None);
        }
        // A parameterized transform cannot be represented as just a URI.
        if item.ty(&*caller)?.payload_fields().len() > 1
            && item
                .payload_field(&mut *caller, 1)?
                .anyref()
                .flatten()
                .is_some()
        {
            return Ok(None);
        }
        let field = item.payload_field(&mut *caller, 0)?;
        let Some(name) = field.anyref().flatten() else {
            return Ok(None);
        };
        let Some(name) = name.rooted_struct(&mut *caller)? else {
            return Ok(None);
        };
        if name.ty(&*caller)?.payload_fields().len() == 0 {
            return Ok(None);
        }
        let field = name.payload_field(&mut *caller, 0)?;
        let Some(text) = field.anyref().flatten() else {
            return Ok(None);
        };
        let Some(text) = text.rooted_array(&mut *caller)? else {
            return Ok(None);
        };
        let name = string(caller, &text)?;
        if !supported(ds::TRANSFORM_ALGORITHM, &name) {
            return Ok(None);
        }
        algorithms.push(name);
    }
    Ok(Some(algorithms))
}

fn handle_field<T>(caller: &mut Caller<'_, T>, value: &Val) -> Result<Option<Handle>> {
    let Some(item) = value.anyref().flatten() else {
        return Ok(None);
    };
    let Some(item) = item.rooted_struct(&mut *caller)? else {
        return Ok(None);
    };
    if item.ty(&*caller)?.payload_fields().len() == 0 {
        return Ok(None);
    }
    item.payload_field(&mut *caller, 0)?
        .externref()
        .flatten()
        .map(|h| h.to_rooted(&mut *caller))
        .transpose()
}

fn key_items<T>(caller: &mut Caller<'_, T>, array: &GuestArray) -> Result<Option<Vec<KeyItem>>> {
    let mut items = Vec::new();
    for index in 0..array.len(&*caller)? {
        let item = array.get(&mut *caller, index)?;
        let Some(handle) = handle_field(caller, &item)? else {
            return Ok(None);
        };
        if let Some(value) = lookup::<XmlKey, _>(caller, &handle)? {
            items.push(KeyItem::Value(value.clone()));
        } else if let Some(value) = lookup::<String, _>(caller, &handle)? {
            items.push(KeyItem::Name(value.clone()));
        } else if let Some(value) = lookup::<Arc<X509Data>, _>(caller, &handle)? {
            items.push(KeyItem::X509(value.clone()));
        } else if let Some(value) = lookup::<Arc<Pgp>, _>(caller, &handle)? {
            items.push(KeyItem::Pgp(value.clone()));
        } else if let Some(value) = lookup::<Arc<Retrieval>, _>(caller, &handle)? {
            items.push(KeyItem::Retrieval(value.clone()));
        } else {
            return Ok(None);
        }
    }
    Ok(Some(items))
}

fn x509_entry<T>(
    from_handle: fn(&Caller<'_, T>, &Handle) -> Result<Option<XmlCertificate>>,
    validate_dn: fn(&str) -> bool,
    caller: &mut Caller<'_, T>,
    item: &Val,
) -> Result<std::result::Result<X509Entry, i32>> {
    let Some(value) = item.anyref().flatten() else {
        return Ok(Err(ds::UNSUPPORTED));
    };
    if let Some(array) = value.rooted_array(&mut *caller)? {
        if !matches!(array.ty(&*caller)?.element_type(), StorageType::I8) {
            return Ok(Err(ds::UNSUPPORTED));
        }
        return bytes(caller, &array).map(|bytes| Ok(X509Entry::SubjectKeyId(bytes)));
    }
    if let Some(handle) = handle_field(caller, item)? {
        if let Some(item) = from_handle(caller, &handle)? {
            return Ok(Ok(X509Entry::Encoded(item)));
        }
        if let Some(issuer) = lookup::<Arc<IssuerSerial>, _>(caller, &handle)? {
            return Ok(Ok(X509Entry::Issuer(issuer.clone())));
        }
    }
    let Some(object) = value.rooted_struct(&mut *caller)? else {
        return Ok(Err(ds::UNSUPPORTED));
    };
    if object.ty(&*caller)?.payload_fields().len() == 1 {
        let field = object.payload_field(&mut *caller, 0)?;
        if let Some(text) = field.anyref().flatten()
            && let Some(chars) = text.rooted_array(&mut *caller)?
            && matches!(chars.ty(&*caller)?.element_type(), StorageType::I16)
        {
            let subject = string(caller, &chars)?;
            return Ok(if validate_dn(&subject) {
                Ok(X509Entry::Subject(subject))
            } else {
                Err(ds::INVALID)
            });
        }
    }
    Ok(Err(ds::UNSUPPORTED))
}

fn native_items<T, V: Clone + 'static>(
    caller: &mut Caller<'_, T>,
    array: &GuestArray,
) -> Result<Option<Vec<V>>> {
    let mut items = Vec::new();
    for index in 0..array.len(&*caller)? {
        let item = array.get(&mut *caller, index)?;
        let Some(handle) = handle_field(caller, &item)? else {
            return Ok(None);
        };
        let Some(value) = lookup::<V, _>(caller, &handle)? else {
            return Ok(None);
        };
        items.push(value.clone());
    }
    Ok(Some(items))
}

pub(in crate::dom) fn link<T: 'static>(
    linker: &mut Linker<T>,
    validate_dn: fn(&str) -> bool,
    sign: crate::Sign,
    verify: crate::Verify,
    codec: crate::KeyCodec<T>,
) -> Result<()> {
    let check = keys::Validate(codec.validate, codec.validate_certificate);
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigKeyValue.name(),
        move |mut caller: Caller<'_, T>, encoded: GuestArray| {
            let key = (codec.decode)(&bytes(&mut caller, &encoded)?);
            key.map(|key| ExternRef::new(&mut caller, key)).transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigPgp.name(),
        |mut caller: Caller<'_, T>, id: Option<GuestArray>, packet: Option<GuestArray>| {
            let id = id.map(|v| bytes(&mut caller, &v)).transpose()?;
            let packet = packet.map(|v| bytes(&mut caller, &v)).transpose()?;
            if id.as_ref().is_some_and(|a| a.len() != 8)
                || packet.as_ref().is_some_and(|a| {
                    a.len() < 3 || a[0] & 0xc0 != 0xc0 || (a[0] & 6 != 6 && a[0] & 5 != 5)
                })
            {
                return Ok(None);
            }
            Ok(Some(ExternRef::new(
                &mut caller,
                Arc::new(Pgp { id, packet }),
            )?))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigRetrieval.name(),
        |mut caller: Caller<'_, T>,
         uri: GuestArray,
         kind: Option<GuestArray>,
         list: Option<GuestArray>| {
            let uri = string(&mut caller, &uri)?;
            let kind = string_argument(&mut caller, kind)?;
            let Some(transforms) = algorithms(&mut caller, list)? else {
                return Ok(None);
            };
            Ok(Some(ExternRef::new(
                &mut caller,
                Arc::new(Retrieval {
                    uri,
                    kind,
                    transforms,
                }),
            )?))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigMarshalKey.name(),
        |mut caller: Caller<'_, T>, info: Handle, parent: Handle, prefix: Option<GuestArray>| {
            let prefix = string_argument(&mut caller, prefix)?.unwrap_or_default();
            if !prefix.is_empty()
                && (!valid_name(&prefix)
                    || prefix.contains(':')
                    || matches!(prefix.as_str(), "xml" | "xmlns"))
            {
                return Ok(ds::INVALID);
            }
            let info = data::<Arc<KeyInfo>, _>(&caller, &info)?;
            let parent = xml(&caller, &parent)?;
            let result = parent.with_tree(|at, tree| {
                info.write(tree, at.id, &prefix)?;
                let root = tree.children(at.id).last()?;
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
                Some(())
            });
            Ok(if result.is_some() {
                ds::OK
            } else {
                ds::INVALID
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigKeyInfo.name(),
        |mut caller: Caller<'_, T>, list: GuestArray, id: Option<GuestArray>| {
            let Some(items) = key_items(&mut caller, &list)? else {
                return Ok((ds::INVALID, None));
            };
            if items.is_empty() {
                return Ok((ds::INVALID, None));
            }
            let info = KeyInfo {
                id: string_argument(&mut caller, id)?,
                items,
            };
            Ok((ds::OK, Some(ExternRef::new(&mut caller, Arc::new(info))?)))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigPublicKey.name(),
        move |mut caller: Caller<'_, T>, token: Handle| {
            let key = data::<XmlKey, _>(&caller, &token)?.clone();
            (codec.public_key)(&mut caller, &key)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigKeyName.name(),
        |mut caller: Caller<'_, T>, name: GuestArray| {
            let name = string(&mut caller, &name)?;
            ExternRef::new(&mut caller, name)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigX509Data.name(),
        move |mut caller: Caller<'_, T>, list: GuestArray| {
            let mut entries = Vec::new();
            for index in 0..list.len(&caller)? {
                let item = list.get(&mut caller, index)?;
                match x509_entry(codec.from_handle, validate_dn, &mut caller, &item)? {
                    Ok(value) => entries.push(value),
                    Err(error) => return Ok((error, None)),
                }
            }
            if entries.is_empty() {
                return Ok((ds::INVALID, None));
            }
            Ok((
                ds::OK,
                Some(ExternRef::new(&mut caller, Arc::new(X509Data(entries)))?),
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigIssuerSerial.name(),
        move |mut caller: Caller<'_, T>, issuer: GuestArray, serial: Handle| {
            let issuer = string(&mut caller, &issuer)?;
            if !validate_dn(&issuer) {
                return Ok(None);
            }
            let serial = unjw_host_wasmtime::host_ref::<unjw::java::numbers::BigInt, _>(
                &caller,
                &serial,
                "invalid BigInteger reference",
            )?
            .clone();
            let value = Arc::new(IssuerSerial { issuer, serial });
            Ok(Some(ExternRef::new(&mut caller, value)?))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigReadKeyInfo.name(),
        move |mut caller: Caller<'_, T>, node: Handle| {
            let node = xml(&caller, &node)?.clone();
            let info = node.with_tree(|at, tree| {
                if is_dsig(tree, at.id, "KeyInfo") {
                    KeyInfo::read(tree, at.id, check)
                } else {
                    None
                }
            });
            info.map(|info| ExternRef::new(&mut caller, Arc::new(info)))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigKeyItem.name(),
        move |mut caller: Caller<'_, T>,
              list: Handle,
              index: i32,
              text: GuestArray,
              bytes: GuestArray| {
            let index = index as usize;
            if let Some(info) = lookup::<Arc<KeyInfo>, _>(&caller, &list)?.cloned() {
                let item = info.items.get(index).context("XML key information index")?;
                let (kind, handle) = match item {
                    KeyItem::Pgp(v) => (ds::PGP_ITEM, ExternRef::new(&mut caller, v.clone())?),
                    KeyItem::Retrieval(v) => {
                        (ds::RETRIEVAL_ITEM, ExternRef::new(&mut caller, v.clone())?)
                    }
                    KeyItem::Value(value) => (
                        ds::KEY_VALUE_ITEM,
                        ExternRef::new(&mut caller, value.clone())?,
                    ),
                    KeyItem::Name(value) => {
                        (ds::NAME_ITEM, ExternRef::new(&mut caller, value.clone())?)
                    }
                    KeyItem::X509(value) => (
                        ds::X509_DATA_ITEM,
                        ExternRef::new(&mut caller, value.clone())?,
                    ),
                };
                return Ok((kind, Some(handle), None, None));
            }
            let data = data::<Arc<X509Data>, _>(&caller, &list)?.clone();
            let entry = data.0.get(index).context("X.509 data index")?;
            match entry {
                X509Entry::Encoded(value) => Ok((
                    match value {
                        XmlCertificate::Certificate(_) => ds::CERTIFICATE_ITEM,
                        XmlCertificate::Crl(_) => ds::CRL_ITEM,
                    },
                    Some((codec.certificate)(&mut caller, value)?),
                    None,
                    None,
                )),
                X509Entry::Issuer(value) => Ok((
                    ds::ISSUER_SERIAL_ITEM,
                    Some(ExternRef::new(&mut caller, value.clone())?),
                    None,
                    None,
                )),
                X509Entry::Subject(value) => {
                    let value = value.clone();
                    Ok((
                        ds::SUBJECT_ITEM,
                        None,
                        Some(char_array(&mut caller, &text, value.encode_utf16())?),
                        None,
                    ))
                }
                X509Entry::SubjectKeyId(value) => {
                    let value = value.clone();
                    Ok((
                        ds::SKI_ITEM,
                        None,
                        None,
                        Some(bytes_array(&mut caller, &bytes, &value)?),
                    ))
                }
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigAlgorithm.name(),
        |mut caller: Caller<'_, T>, kind: i32, name: GuestArray| {
            let name = string(&mut caller, &name)?;
            Ok(if supported(kind, &name) {
                ds::OK
            } else {
                ds::UNSUPPORTED
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigReference.name(),
        |mut caller: Caller<'_, T>,
         uri: Option<GuestArray>,
         algorithm: GuestArray,
         transforms: Option<GuestArray>,
         reference_type: Option<GuestArray>,
         id: Option<GuestArray>,
         expected: Option<GuestArray>| {
            let Some(transforms) = algorithms(&mut caller, transforms)? else {
                return Ok((ds::INVALID, None));
            };
            let expected = expected
                .map(|value| bytes(&mut caller, &value))
                .transpose()?;
            let reference = Reference {
                uri: string_argument(&mut caller, uri)?,
                digest: string(&mut caller, &algorithm)?,
                transforms,
                reference_type: string_argument(&mut caller, reference_type)?,
                id: string_argument(&mut caller, id)?,
                supplied_digest: expected.clone(),
                values: Mutex::new(Digests {
                    input: None,
                    expected,
                    calculated: None,
                }),
            };
            Ok((
                ds::OK,
                Some(ExternRef::new(&mut caller, Arc::new(reference))?),
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigInfo.name(),
        |mut caller: Caller<'_, T>,
         canonical: GuestArray,
         method: GuestArray,
         list: GuestArray,
         id: Option<GuestArray>| {
            let Some(references) = native_items::<_, Arc<Reference>>(&mut caller, &list)? else {
                return Ok((ds::INVALID, None));
            };
            if references.is_empty() {
                return Ok((ds::INVALID, None));
            }
            let info = Info {
                canonical_bytes: Mutex::new(None),
                canonical: string(&mut caller, &canonical)?,
                method: string(&mut caller, &method)?,
                references,
                id: string_argument(&mut caller, id)?,
            };
            Ok((ds::OK, Some(ExternRef::new(&mut caller, Arc::new(info))?)))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigNew.name(),
        |mut caller: Caller<'_, T>,
         info: Handle,
         id: Option<GuestArray>,
         value_id: Option<GuestArray>,
         key_info: Option<Handle>| {
            let info = data::<Arc<Info>, _>(&caller, &info)?.clone();
            let signature = Signature {
                info,
                key_info: key_info
                    .as_ref()
                    .map(|key| data::<Arc<KeyInfo>, _>(&caller, key).cloned())
                    .transpose()?,
                id: string_argument(&mut caller, id)?,
                value_id: string_argument(&mut caller, value_id)?,
                location: Mutex::new(None),
            };
            ExternRef::new(&mut caller, Arc::new(signature))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigRead.name(),
        move |mut caller: Caller<'_, T>, node: Handle| {
            let node = xml(&caller, &node)?.clone();
            let Some(parsed) = node.with_tree(|at, tree| read_signature(tree, at.id, check)) else {
                return Ok((ds::INVALID, None));
            };
            let signature = Arc::new(Signature {
                info: parsed.info,
                key_info: parsed.key_info,
                id: parsed.id,
                value_id: parsed.value_id,
                location: Mutex::new(Some((node, parsed.value))),
            });
            Ok((ds::OK, Some(ExternRef::new(&mut caller, signature)?)))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigApply.name(),
        |mut caller: Caller<'_, T>, registered: Option<Handle>, index: i32, buffer: Handle| {
            let bytes = crate::take_bytes(&caller, &buffer)?;
            let inputs = signing_inputs(&caller, registered.as_ref())?;
            inputs
                .lock_unpoisoned()
                .applied
                .insert(index as usize, bytes);
            ExternRef::new(&mut caller, inputs)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigCachedNode.name(),
        |caller: Caller<'_, T>, handle: Handle, index: i32| {
            let reference = data::<Arc<Reference>, _>(&caller, &handle)?;
            let node = reference
                .values
                .lock_unpoisoned()
                .input
                .as_ref()
                .and_then(|input| input.nodes.get(index as usize))
                .cloned();
            Ok(node.map_or((0, 0), |node| {
                let (kind, id) = node.tag_and_id();
                (kind, id as i32)
            }))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigRun.name(),
        move |mut caller: Caller<'_, T>,
              operation: i32,
              item: Handle,
              node: Handle,
              before: Option<Handle>,
              prefix: Option<GuestArray>,
              key: Option<GuestArray>,
              registered: Option<Handle>| {
            let cache = operation < 0;
            let operation = operation & i32::MAX;
            let node = xml(&caller, &node)?.clone();
            let inputs = signing_inputs(&caller, registered.as_ref())?;
            let inputs = inputs.lock_unpoisoned();
            let ids = &inputs.ids;
            let key = key
                .map(|key| bytes(&mut caller, &key))
                .transpose()?
                .map(zeroize::Zeroizing::new);
            let valid = if operation == ds::VERIFY_REFERENCE {
                let reference = data::<Arc<Reference>, _>(&caller, &item)?;
                node.with_tree(|at, tree| {
                    let (computed, input) =
                        reference_digest(reference, tree, at, at.id, ids, cache)?;
                    let mut values = reference.values.lock().ok()?;
                    let valid = compare(values.expected.as_deref()?, &computed);
                    values.calculated = Some(computed);
                    values.input = input;
                    Some(valid)
                })
            } else {
                let Some(key) = key else {
                    return Ok((ds::FAILED, 0));
                };
                let item = data::<Arc<Signature>, _>(&caller, &item)?.clone();
                if operation == ds::SIGN {
                    let prefix = string_argument(&mut caller, prefix)?.unwrap_or_default();
                    let next = before.as_ref().map(|next| xml(&caller, next)).transpose()?;
                    item.sign(&node, next, &prefix, &key, &inputs, cache, sign)
                        .map(|()| true)
                } else {
                    item.verify(
                        &node,
                        &key,
                        ids,
                        operation == ds::VERIFY,
                        cache,
                        verify,
                        check,
                    )
                }
            };
            Ok(match valid {
                Some(valid) => (ds::OK, i32::from(valid)),
                None => (ds::FAILED, 0),
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigText.name(),
        |mut caller: Caller<'_, T>, item: Handle, field: i32, index: i32, template: GuestArray| {
            let text = if let Some(info) = lookup::<Arc<Info>, _>(&caller, &item)? {
                match field {
                    ds::ID => info.id.as_deref(),
                    ds::CANONICAL_URI => Some(info.canonical.as_str()),
                    ds::SIGNATURE_URI => Some(info.method.as_str()),
                    _ => None,
                }
            } else if let Some(reference) = lookup::<Arc<Reference>, _>(&caller, &item)? {
                match field {
                    ds::ID => reference.id.as_deref(),
                    ds::URI => reference.uri.as_deref(),
                    ds::TYPE => reference.reference_type.as_deref(),
                    ds::DIGEST_URI => Some(reference.digest.as_str()),
                    ds::CANONICAL_URI => {
                        reference.transforms.get(index as usize).map(String::as_str)
                    }
                    _ => None,
                }
            } else if let Some(r) = lookup::<Arc<Retrieval>, _>(&caller, &item)? {
                match field {
                    ds::URI => Some(r.uri.as_str()),
                    ds::TYPE => r.kind.as_deref(),
                    ds::CANONICAL_URI => r.transforms.get(index as usize).map(String::as_str),
                    _ => None,
                }
            } else if let Some(name) = lookup::<String, _>(&caller, &item)? {
                Some(name.as_str())
            } else if let Some(issuer) = lookup::<Arc<IssuerSerial>, _>(&caller, &item)? {
                Some(issuer.issuer.as_str())
            } else if let Some(key_info) = lookup::<Arc<KeyInfo>, _>(&caller, &item)? {
                key_info.id.as_deref()
            } else {
                let signature = data::<Arc<Signature>, _>(&caller, &item)?;
                match field {
                    ds::ID => signature.id.as_deref(),
                    ds::SIGNATURE_VALUE_ID => signature.value_id.as_deref(),
                    ds::SIGNATURE_URI => Some(signature.info.method.as_str()),
                    _ => None,
                }
            }
            .map(str::to_owned);
            text.map(|text| char_array(&mut caller, &template, text.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigValue.name(),
        |mut caller: Caller<'_, T>, item: Handle, field: i32, template: GuestArray| {
            let bytes = if matches!(field, ds::PGP_ID | ds::PGP_PACKET) {
                let value = data::<Arc<Pgp>, _>(&caller, &item)?;
                if field == ds::PGP_ID {
                    value.id.clone()
                } else {
                    value.packet.clone()
                }
            } else if field == ds::CANONICAL_BYTES {
                data::<Arc<Info>, _>(&caller, &item)?
                    .canonical_bytes
                    .lock_unpoisoned()
                    .clone()
            } else if field == ds::SIGNATURE_VALUE {
                let signature = data::<Arc<Signature>, _>(&caller, &item)?;
                signature
                    .location
                    .lock_unpoisoned()
                    .as_ref()
                    .map(|(_, value)| value.clone())
            } else {
                let reference = data::<Arc<Reference>, _>(&caller, &item)?;
                let digest = reference.values.lock_unpoisoned();
                if field == ds::DIGEST_BYTES {
                    digest.input.as_ref().map(|input| input.bytes.clone())
                } else if field == ds::EXPECTED_DIGEST {
                    digest.expected.clone()
                } else {
                    digest.calculated.clone()
                }
            };
            bytes
                .map(|bytes| bytes_array(&mut caller, &template, &bytes))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigPart.name(),
        |mut caller: Caller<'_, T>, item: Handle, field: i32, index: i32| {
            let handle = match field {
                ds::CACHED_DATA => {
                    let reference = data::<Arc<Reference>, _>(&caller, &item)?;
                    let document = reference
                        .values
                        .lock_unpoisoned()
                        .input
                        .as_ref()
                        .and_then(|input| input.document.clone());
                    document
                        .map(|doc| {
                            ExternRef::new(
                                &mut caller,
                                unjw_host_wasmtime::document(Node::Xml(doc)),
                            )
                        })
                        .transpose()?
                }
                ds::SIGNED_INFO => {
                    let info = data::<Arc<Signature>, _>(&caller, &item)?.info.clone();
                    Some(ExternRef::new(&mut caller, info)?)
                }
                ds::KEY_INFO => {
                    let key = data::<Arc<Signature>, _>(&caller, &item)?.key_info.clone();
                    key.map(|info| ExternRef::new(&mut caller, info))
                        .transpose()?
                }
                ds::ISSUER_SERIAL_NUMBER => {
                    let issuer = data::<Arc<IssuerSerial>, _>(&caller, &item)?;
                    let serial = issuer.serial.clone();
                    Some(ExternRef::new(&mut caller, serial)?)
                }
                _ => {
                    let info = data::<Arc<Info>, _>(&caller, &item)?;
                    let reference = info.references.get(index as usize).cloned();
                    reference
                        .map(|reference| ExternRef::new(&mut caller, reference))
                        .transpose()?
                }
            };
            Ok(handle)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigCount.name(),
        |caller: Caller<'_, T>, item: Handle, field: i32| {
            if field == ds::CACHED_DATA {
                let reference = data::<Arc<Reference>, _>(&caller, &item)?;
                let values = reference.values.lock_unpoisoned();
                return Ok(values
                    .input
                    .as_ref()
                    .map_or(-1, |input| input.nodes.len() as i32));
            }
            let length = if field == ds::REFERENCES {
                data::<Arc<Info>, _>(&caller, &item)?.references.len()
            } else if field == ds::KEY_VALUES {
                data::<Arc<KeyInfo>, _>(&caller, &item)?.items.len()
            } else if field == ds::X509_ENTRIES {
                data::<Arc<X509Data>, _>(&caller, &item)?.0.len()
            } else if let Some(r) = lookup::<Arc<Retrieval>, _>(&caller, &item)? {
                r.transforms.len()
            } else {
                data::<Arc<Reference>, _>(&caller, &item)?.transforms.len()
            };
            Ok(length as i32)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlDsigId.name(),
        |mut caller: Caller<'_, T>,
         registry: Option<Handle>,
         element: Handle,
         namespace: Option<GuestArray>,
         name: GuestArray| {
            let namespace = string_argument(&mut caller, namespace)?;
            let name = string(&mut caller, &name)?;
            let element = xml(&caller, &element)?.clone();
            let value = element.with_tree(|at, tree| {
                let attribute = tree.find_attribute(
                    at.id,
                    &name,
                    namespace.as_deref().filter(|value| !value.is_empty()),
                    true,
                )?;
                String::from_utf16(&tree.attribute_value(attribute)).ok()
            });
            let Some(value) = value.filter(|value| !value.is_empty()) else {
                return Ok((ds::INVALID, registry));
            };
            let ids = match &registry {
                Some(registry) => data::<IdRegistry, _>(&caller, registry)?.clone(),
                None => Arc::new(Mutex::new(Vec::new())),
            };
            ids.lock_unpoisoned().push((value, element));
            let result = match registry {
                Some(registry) => registry,
                None => ExternRef::new(&mut caller, ids)?,
            };
            Ok((ds::OK, Some(result)))
        },
    )?;
    Ok(())
}
