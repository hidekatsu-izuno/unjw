//! Document markers contain only IDs. The corresponding Java objects live in guest arrays.

use unjw_host_wasmtime::object::RootedGcExt as _;
use unjw_host_wasmtime::MutexExt;
use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

use indexmap::{IndexMap, IndexSet};
use unjw::wasm::archive_runtime::{self as abi, Import, document as doc};
use wasmtime::{
    Caller, EqRef, ExternRef, Linker, Result, Rooted, StructRef, Val, ensure, error::Context,
};

use super::{Handle, data};
use super::{Builder, Json, stored};
use unjw_host_wasmtime::{
    GuestArray, array,
    object::Payload,
};

const MARKER: usize = 0;
const VALUE: usize = 1;
const RESOLVED: usize = 2;

pub(super) fn marker(kind: i32) -> Result<Json> {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    ensure!(
        matches!(kind, doc::NUMBER | doc::OBJECT | doc::ARRAY),
        "invalid retained JSON type"
    );
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    Ok(Json::Retained(id, kind))
}

fn cell_at<T>(
    caller: &mut Caller<'_, T>,
    cells: &GuestArray,
    index: u32,
) -> Result<(u64, Rooted<StructRef>)> {
    let value = cells.get(&mut *caller, index)?;
    let cell = value
        .anyref()
        .flatten()
        .context("missing JSON retention cell")?;
    let cell = cell
        .rooted_struct(&mut *caller)?
        .context("invalid JSON retention cell")?;
    let marker = cell.payload_field(&mut *caller, MARKER)?;
    let marker = marker
        .externref()
        .flatten()
        .context("missing JSON retention marker")?
        .to_rooted(&mut *caller)?;
    let Json::Retained(id, _) = stored(&*caller, &marker)? else {
        wasmtime::bail!("invalid JSON retention marker");
    };
    Ok((*id, cell))
}

pub(super) fn original<T>(
    caller: &mut Caller<'_, T>,
    marker: &Json,
    cells: Option<&GuestArray>,
) -> Result<Option<Rooted<EqRef>>> {
    let Json::Retained(wanted, _) = marker else {
        return Ok(None);
    };
    let cells = cells.context("missing Java references for retained JSON values")?;
    for index in 0..cells.len(&*caller)? {
        let (id, cell) = cell_at(caller, cells, index)?;
        if id == *wanted {
            let value = cell.payload_field(&mut *caller, VALUE)?;
            let value = value
                .anyref()
                .flatten()
                .context("missing original JSON value")?;
            return value.rooted_eqref(caller);
        }
    }
    wasmtime::bail!("missing Java object for retained JSON value")
}

fn marker_ids<'a>(values: impl Iterator<Item = &'a Json>) -> IndexSet<u64> {
    values
        .filter_map(|value| match value {
            Json::Retained(id, _) => Some(*id),
            _ => None,
        })
        .collect()
}

fn project_builder<T>(
    caller: &mut Caller<'_, T>,
    builder: &Handle,
    previous: Option<GuestArray>,
    incoming: Option<GuestArray>,
) -> Result<Option<GuestArray>> {
    if previous.is_none() && incoming.is_none() {
        return Ok(None);
    }
    let ids = {
        let builder = data::<Mutex<Builder>, _>(caller, builder)?
            .lock_unpoisoned();
        match &*builder {
            Builder::Object(values, _) => marker_ids(values.values()),
            Builder::Array(values) => marker_ids(values.iter()),
        }
    };
    project(caller, ids, previous.into_iter().chain(incoming))
}

pub(super) fn project_document<T>(
    caller: &mut Caller<'_, T>,
    value: &Json,
    previous: Option<GuestArray>,
    incoming: Option<GuestArray>,
) -> Result<Option<GuestArray>> {
    project_sources(caller, value, previous.into_iter().chain(incoming))
}

pub(super) fn project_sources<T>(
    caller: &mut Caller<'_, T>,
    value: &Json,
    sources: impl IntoIterator<Item = GuestArray>,
) -> Result<Option<GuestArray>> {
    let mut sources = sources.into_iter().peekable();
    if sources.peek().is_none() {
        return Ok(None);
    }
    let ids = match value {
        Json::Object(values) => marker_ids(values.values()),
        Json::Array(values) => marker_ids(values.iter()),
        _ => return Ok(None),
    };
    project(caller, ids, sources)
}

fn project<T>(
    caller: &mut Caller<'_, T>,
    ids: IndexSet<u64>,
    sources: impl IntoIterator<Item = GuestArray>,
) -> Result<Option<GuestArray>> {
    if ids.is_empty() {
        return Ok(None);
    }
    let mut sources = sources.into_iter();
    let Some(template) = sources.next() else {
        return Ok(None);
    };
    let mut cells = HashMap::new();
    for source in std::iter::once(template).chain(sources) {
        for index in 0..source.len(&*caller)? {
            let (id, cell) = cell_at(caller, &source, index)?;
            if ids.contains(&id) {
                cells.insert(id, cell);
            }
        }
        if cells.len() == ids.len() {
            break;
        }
    }
    let ordered = ids
        .into_iter()
        .map(|id| {
            let cell = cells.get(&id).context("missing retained JSON cell")?;
            Ok(Val::AnyRef(Some(cell.to_anyref().into())))
        })
        .collect::<Result<Vec<_>>>()?;
    array(caller, &template, &ordered).map(Some)
}

fn resolve(source: &Json, values: &HashMap<u64, Json>) -> Result<Json> {
    let replace = |value: &Json| match value {
        Json::Retained(id, _) => values
            .get(id)
            .cloned()
            .context("missing resolved JSON value"),
        other => Ok(other.clone()),
    };
    match source {
        Json::Object(object) => {
            let members = object
                .iter()
                .map(|(key, value)| Ok((key.clone(), replace(value)?)))
                .collect::<Result<IndexMap<_, _>>>()?;
            Ok(Json::Object(Arc::new(members)))
        }
        Json::Array(array) => {
            let items = array.iter().map(replace).collect::<Result<Vec<_>>>()?;
            Ok(Json::Array(Arc::new(items)))
        }
        other => replace(other),
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::JsonRetainedGet.name(),
        |mut caller: Caller<'_, T>,
         marker: Handle,
         cells: GuestArray|
         -> Result<Option<Rooted<EqRef>>> {
            let marker = stored(&caller, &marker)?.clone();
            original(&mut caller, &marker, Some(&cells))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::JsonRetainedProject.name(),
        |mut caller: Caller<'_, T>,
         builder: Handle,
         previous: Option<GuestArray>,
         incoming: Option<GuestArray>| {
            project_builder(&mut caller, &builder, previous, incoming)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::JsonRetainedResolve.name(),
        |mut caller: Caller<'_, T>, source: Handle, cells: GuestArray| -> Result<Handle> {
            let mut resolved = HashMap::new();
            for index in 0..cells.len(&caller)? {
                let (id, cell) = cell_at(&mut caller, &cells, index)?;
                let handle = cell
                    .payload_field(&mut caller, RESOLVED)?
                    .externref()
                    .flatten()
                    .context("missing materialized JSON value")?
                    .to_rooted(&mut caller)?;
                resolved.insert(id, stored(&caller, &handle)?.clone());
            }
            let value = resolve(stored(&caller, &source)?, &resolved)?;
            ExternRef::new(&mut caller, unjw_host_wasmtime::document(value))
        },
    )?;
    Ok(())
}
