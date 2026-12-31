//! Copy only completed application log records. Nothing in the export queue
//! references the guest heap, the servlet request or command arguments.
use super::{
    GuestRef, Object, Runtime, http,
    object::{Payload, PayloadType, RootedGcExt as _},
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    time::{SystemTime, UNIX_EPOCH},
};
use unjw::wasm::archive_runtime::{Import, MODULE};
use wasmtime::{Caller, Func, Linker, Result, Rooted, TypedFunc, error::Context};

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::TelemetryEnabled.name(),
        move |mut c: Caller<'_, T>| i32::from(runtime(c.data_mut()).telemetry.is_some()),
    )?;
    linker.func_wrap(
        MODULE,
        Import::TelemetryLog.name(),
        move |mut c: Caller<'_, T>, builder: Object, read: Option<Func>| -> Result<i32> {
            if let Some(sender) = runtime(c.data_mut()).telemetry.clone() {
                let read = read.context("missing log value reader")?.typed(&c)?;
                match log(&mut c, builder, &read)? {
                    Encoded::Ready(record) => sender.log(record),
                    Encoded::Cycle => return Ok(1),
                    Encoded::Invalid => {
                        static WARNED: std::sync::Once = std::sync::Once::new();
                        WARNED.call_once(|| eprintln!("unjw: skipping invalid OTLP log record"));
                    }
                }
            }
            Ok(0)
        },
    )?;
    Ok(())
}

enum Encoded {
    Ready(Vec<u8>),
    Invalid,
    Cycle,
}

fn object<T>(c: &mut Caller<'_, T>, source: &Object, index: usize) -> Result<Option<Object>> {
    match source.payload_field(&mut *c, index)?.anyref().flatten() {
        Some(value) => value.rooted_struct(c),
        None => Ok(None),
    }
}

fn text<T>(c: &mut Caller<'_, T>, source: &Object, index: usize) -> Result<Option<String>> {
    let Some(s) = object(c, source, index)? else {
        return Ok(None);
    };
    let chars = s
        .payload_field(&mut *c, 0)?
        .anyref()
        .flatten()
        .context("missing log string")?
        .rooted_array(&mut *c)?
        .context("invalid log string")?;
    http::string(c, &chars).map(Some)
}

fn scalar<T>(c: &mut Caller<'_, T>, boxed: Object, kind: i32) -> Result<Option<Value>> {
    let raw = boxed.payload_field(&mut *c, 0)?;
    Ok(match kind {
        0 => {
            let Some(reference) = raw.anyref().flatten() else {
                return Ok(None);
            };
            let Some(chars) = reference.rooted_array(&mut *c)? else {
                return Ok(None);
            };
            Some(json!({"stringValue":http::string(c, &chars)?}))
        }
        1 => raw.i32().map(|n| json!({"boolValue": n != 0})),
        2 => raw.i64().map(|n| json!({"intValue": n.to_string()})),
        3 => raw.f64().map(|x| {
            let number = if x.is_finite() {
                Value::from(x)
            } else if x.is_nan() {
                Value::from("NaN")
            } else if x.is_sign_negative() {
                Value::from("-Infinity")
            } else {
                Value::from("Infinity")
            };
            json!({"doubleValue": number})
        }),
        _ => None,
    })
}

type Reader = TypedFunc<(GuestRef, i32), GuestRef>;

// Keep nested OTLP values off the native stack during traversal, serialization
// and drop. Only ancestors count as cycles, never previously completed siblings.
fn structured<T>(c: &mut Caller<'_, T>, read: &Reader, input: Object) -> Result<Encoded> {
    struct Frame {
        owner: Object,
        list: Rooted<wasmtime::ArrayRef>,
        index: u32,
        pairs: bool,
        close_pair: bool,
    }
    let mut path: Vec<Frame> = Vec::new();
    let mut out = Vec::new();
    let mut next = Some((input, false));
    loop {
        if let Some((input, pair)) = next.take() {
            for ancestor in &path {
                if Rooted::ref_eq(&*c, &ancestor.owner, &input)? {
                    return Ok(Encoded::Cycle);
                }
            }
            let Some(node) = read.call(&mut *c, (Some(input.to_eqref()), i32::from(pair)))? else {
                return Ok(Encoded::Invalid);
            };
            let node = node.unwrap_rooted_struct(&mut *c)?;
            if pair {
                let Some(key) = text(c, &node, 1)? else {
                    return Ok(Encoded::Invalid);
                };
                write_key(&mut out, &key)?;
            }
            let kind = node.payload_field(&mut *c, 3)?.i32().unwrap_or(-1);
            match kind {
                0..=3 => {
                    let Some(raw) = object(c, &node, 2)? else {
                        return Ok(Encoded::Invalid);
                    };
                    let Some(v) = scalar(c, raw, kind)? else {
                        return Ok(Encoded::Invalid);
                    };
                    serde_json::to_writer(&mut out, &v)?;
                }
                4 | 5 => {
                    let field = node.payload_field(&mut *c, 2)?;
                    let Some(raw) = field.anyref().flatten() else {
                        return Ok(Encoded::Invalid);
                    };
                    let list = raw.unwrap_rooted_array(&mut *c)?;
                    out.extend_from_slice(if kind == 5 {
                        br#"{"kvlistValue":{"values":["#
                    } else {
                        br#"{"arrayValue":{"values":["#
                    });
                    path.push(Frame {
                        owner: input,
                        list,
                        index: 0,
                        pairs: kind == 5,
                        close_pair: pair,
                    });
                    continue;
                }
                6 => serde_json::to_writer(&mut out, &json!({"bytesValue":text(c,&node,2)?}))?,
                7 => out.extend_from_slice(b"{}"),
                _ => return Ok(Encoded::Invalid),
            }
            if pair {
                out.push(b'}');
            }
        }
        let Some(frame) = path.last_mut() else {
            return Ok(Encoded::Ready(out));
        };
        if frame.index == frame.list.len(&*c)? {
            out.extend_from_slice(b"]}}");
            if frame.close_pair {
                out.push(b'}');
            }
            path.pop();
        } else {
            if frame.index != 0 {
                out.push(b',');
            }
            let item = frame.list.get(&mut *c, frame.index)?;
            let Some(raw) = item.anyref().flatten() else {
                return Ok(Encoded::Invalid);
            };
            next = Some((raw.unwrap_rooted_struct(&mut *c)?, frame.pairs));
            frame.index += 1;
        }
    }
}

fn write_key(out: &mut Vec<u8>, key: &str) -> Result<()> {
    out.extend_from_slice(br#"{"key":"#);
    serde_json::to_writer(&mut *out, key)?;
    out.extend_from_slice(br#","value":"#);
    Ok(())
}

fn value<T>(c: &mut Caller<'_, T>, node: &Object, kind: i32) -> Result<Option<Value>> {
    if (4..=7).contains(&kind) {
        let raw = node.payload_field(&mut *c, 2)?;
        let Some(reference) = raw.anyref().flatten() else {
            return Ok(None);
        };
        let Some(list) = reference.rooted_array(&mut *c)? else {
            return Ok(None);
        };
        let len = list.len(&*c)?;
        let mut items = Vec::with_capacity(len as usize);
        for index in 0..len {
            let raw = list.get(&mut *c, index)?;
            let Some(reference) = raw.anyref().flatten() else {
                return Ok(None);
            };
            let Some(item) = reference.rooted_struct(&mut *c)? else {
                return Ok(None);
            };
            let Some(v) = scalar(c, item, kind - 4)? else {
                return Ok(None);
            };
            items.push(v);
        }
        return Ok(Some(json!({"arrayValue":{"values": items}})));
    }
    let Some(boxed) = object(c, node, 2)? else {
        return Ok(None);
    };
    scalar(c, boxed, kind)
}

fn log<T>(c: &mut Caller<'_, T>, builder: Object, read: &Reader) -> Result<Encoded> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
        .to_string();
    let mut scope = json!({"name":text(c,&builder,0)?.unwrap_or_default()});
    if let Some(version) = text(c, &builder, 1)? {
        scope["version"] = version.into();
    }
    let mut record = json!({});
    if builder.ty(&*c)?.payload_fields().len() >= 15
        && let Some(trace) = text(c, &builder, 12)?
        && let Some(span) = text(c, &builder, 13)?
        && let Some(flags) = text(c, &builder, 14)?
        && let Ok(flags) = u8::from_str_radix(&flags, 16)
    {
        record["traceId"] = trace.into();
        record["spanId"] = span.into();
        if flags != 0 {
            record["flags"] = flags.into();
        }
    }
    for (slot, key) in [(8, "timeUnixNano"), (9, "observedTimeUnixNano")] {
        let timestamp = if let Some(n) = object(c, &builder, slot)? {
            n.payload_field(&mut *c, 0)?
                .i64()
                .map(|n| (n as u64).to_string())
        } else {
            None
        };
        record[key] = timestamp.unwrap_or_else(|| now.clone()).into();
    }
    let mut structured_body = None;
    if let Some(body) = object(c, &builder, 10)? {
        match structured(c, read, body)? {
            Encoded::Ready(v) => structured_body = Some(v),
            failure => return Ok(failure),
        }
    } else if let Some(body) = text(c, &builder, 3)? {
        record["body"] = json!({"stringValue":body});
    }
    for (i, key) in [(4, "severityText"), (5, "eventName")] {
        if let Some(s) = text(c, &builder, i)? {
            record[key] = s.into();
        }
    }
    if let Some(level) = object(c, &builder, 6)? {
        record["severityNumber"] = level
            .payload_field(&mut *c, 1)?
            .i32()
            .unwrap_or_default()
            .into();
    }
    let mut attrs = BTreeMap::new();
    let mut next = object(c, &builder, 7)?;
    while let Some(node) = next {
        let kind = node.payload_field(&mut *c, 3)?.i32().unwrap_or_default();
        if let Some(key) = text(c, &node, 1)?
            && !key.is_empty()
            && !attrs.contains_key(&key)
        {
            if kind == 8 {
                if let Some(input) = object(c, &node, 2)? {
                    match structured(c, read, input)? {
                        Encoded::Ready(v) => {
                            attrs.insert(key, v);
                        }
                        failure => return Ok(failure),
                    }
                }
            } else if let Some(val) = value(c, &node, kind)? {
                attrs.insert(key, serde_json::to_vec(&val)?);
            }
        }
        next = object(c, &node, 0)?;
    }
    let mut out = Vec::new();
    out.extend_from_slice(br#"{"scope":"#);
    serde_json::to_writer(&mut out, &scope)?;
    if let Some(url) = text(c, &builder, 2)? {
        out.extend_from_slice(br#","schemaUrl":"#);
        serde_json::to_writer(&mut out, &url)?;
    }
    out.extend_from_slice(br#","logRecords":[{"#);
    // Timestamps are always present, so optional fields always follow a comma.
    for (index, (key, field)) in record
        .as_object()
        .context("expected log fields")?
        .iter()
        .enumerate()
    {
        if index != 0 {
            out.push(b',');
        }
        serde_json::to_writer(&mut out, key)?;
        out.push(b':');
        serde_json::to_writer(&mut out, field)?;
    }
    if let Some(body) = structured_body {
        out.extend_from_slice(br#","body":"#);
        out.extend_from_slice(&body);
    }
    if !attrs.is_empty() {
        out.extend_from_slice(br#","attributes":["#);
        for (i, (key, bytes)) in attrs.into_iter().enumerate() {
            if i != 0 {
                out.push(b',');
            }
            write_key(&mut out, &key)?;
            out.extend_from_slice(&bytes);
            out.push(b'}');
        }
        out.push(b']');
    }
    out.extend_from_slice(b"}]}");
    Ok(Encoded::Ready(out))
}
