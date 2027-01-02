//! Context-relative lookup in a compiled WAR's document root.

use crate::runtime_cli::archive::object::PayloadAllocator;

use std::{
    collections::BTreeMap,
    ops::Bound::{Included, Unbounded},
    sync::Arc,
};

use unjw::wasm::archive_runtime::{self as abi, Import, web};
use wasmtime::{ArrayRef, ArrayRefPre, Caller, Linker, Rooted, StructRef, Val};

use super::{GuestArray, Host, char_array, static_files::Validators, string};
use crate::runtime_cli::servlet_path;

#[derive(Default)]
pub(super) struct Catalogue {
    paths: BTreeMap<Arc<str>, i32>,
    entries: Vec<Entry>,
    // Only a shadowed directory needs a second lookup ID for a trailing slash.
    alternates: BTreeMap<String, Option<i32>>,
}

struct Entry {
    path: Arc<str>,
    range: (i32, i32),
    validators: Option<Validators>,
}

impl Catalogue {
    pub(super) fn new(web: &web::Resources) -> anyhow::Result<Self> {
        let mut catalogue = Self::default();
        let mut offset = 0_i32;
        for (path, file) in &web.files {
            let length = i32::try_from(file.len())?;
            let validators = file.static_file.then(|| Validators::new(file)).transpose()?;
            catalogue.insert(Arc::from(path.as_str()), (offset, length), validators)?;
            offset = offset
                .checked_add(length)
                .ok_or_else(|| anyhow::anyhow!("web resource index exceeds JVM limits"))?;
        }
        for path in &web.directories {
            catalogue.insert(Arc::from(path.as_str()), (-1, 0), None)?;
        }
        for path in &web.collisions {
            let directory = if web.files.contains_key(path) {
                let name = catalogue
                    .paths
                    .get_key_value(path.as_str())
                    .unwrap()
                    .0
                    .clone();
                Some(catalogue.push(name, (-1, 0), None)?)
            } else {
                None
            };
            catalogue.alternates.insert(path.clone(), directory);
        }
        Ok(catalogue)
    }

    fn insert(
        &mut self,
        path: Arc<str>,
        range: (i32, i32),
        validators: Option<Validators>,
    ) -> anyhow::Result<()> {
        // Classpath URL entries use nonnegative offsets into the Wasm table.
        anyhow::ensure!(
            path.starts_with('/'),
            "web resource path must be context relative"
        );
        let entry = self.push(path.clone(), range, validators)?;
        if let Some(previous) = self.paths.insert(path, entry) {
            anyhow::bail!(
                "duplicate web resource path {}",
                self.entry(previous).unwrap().path
            );
        }
        Ok(())
    }

    fn push(
        &mut self,
        path: Arc<str>,
        range: (i32, i32),
        validators: Option<Validators>,
    ) -> anyhow::Result<i32> {
        let entry = i32::try_from(-2_i64 - i64::try_from(self.entries.len())?)?;
        self.entries.push(Entry {
            path,
            range,
            validators,
        });
        Ok(entry)
    }

    fn entry(&self, id: i32) -> Option<&Entry> {
        let index = usize::try_from(-2 - i64::from(id)).ok()?;
        self.entries.get(index)
    }

    pub(super) fn id(&self, path: &str) -> Option<i32> {
        self.paths.get(path).copied()
    }

    pub(super) fn file_path(&self, id: i32) -> Option<&str> {
        self.entry(id)
            .filter(|entry| entry.range.0 >= 0)
            .map(|entry| entry.path.as_ref())
    }

    pub(super) fn static_metadata(&self, id: i32) -> Option<(i32, &Validators)> {
        let entry = self.entry(id)?;
        Some((entry.range.0, entry.validators.as_ref()?))
    }

    fn children(&self, path: &str) -> Vec<(Arc<str>, bool)> {
        let prefix = format!("{}/", path.trim_end_matches('/'));
        let mut children = Vec::new();
        let mut lower = prefix.clone();
        let mut entries = self
            .paths
            .range::<str, _>((Included(lower.as_str()), Unbounded));
        while let Some((name, id)) = entries.next() {
            let Some(suffix) = name.strip_prefix(prefix.as_str()) else {
                break;
            };
            if suffix.is_empty() {
                continue;
            }
            if let Some(slash) = suffix.find('/') {
                // All descendants have the same byte prefix through '/'.
                // Seek past it without skipping siblings like "lib0" or
                // requiring explicit directory entries.
                lower.truncate(prefix.len());
                lower.push_str(&suffix[..slash]);
                lower.push('0'); // ASCII successor of '/'
                entries = self
                    .paths
                    .range::<str, _>((Included(lower.as_str()), Unbounded));
                continue;
            }
            let directory = self.entry(*id).is_some_and(|entry| entry.range.0 < 0);
            let both = self.alternates.contains_key(name.as_ref());
            if !directory || both {
                children.push((name.clone(), false));
            }
            if directory || both {
                children.push((name.clone(), true));
            }
        }
        children
    }
}

pub(super) fn link(linker: &mut Linker<Host>) -> wasmtime::Result<()> {
    linker.func_wrap(abi::MODULE, Import::ServletResource.name(), find)?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletResourceRange.name(),
        |caller: Caller<'_, Host>, id: i32| {
            caller
                .data()
                .resources
                .entry(id)
                .map_or((-1, 0), |entry| entry.range)
        },
    )?;
    linker.func_wrap(abi::MODULE, Import::ServletResourceText.name(), text)?;
    linker.func_wrap(abi::MODULE, Import::ServletResourcePaths.name(), paths)?;
    Ok(())
}

fn find(mut caller: Caller<'_, Host>, raw: Option<GuestArray>) -> wasmtime::Result<i32> {
    let Some(raw) = raw else {
        return Ok(web::INVALID_PATH);
    };
    let raw = string(&mut caller, &raw)?;
    // By default Tomcat accepts relative names for URL and stream lookups.
    // Directory listing still requires an absolute context path.
    let absolute;
    let name = if raw.starts_with('/') {
        raw.as_str()
    } else if caller.data().context_get_resource_requires_slash {
        return Ok(web::INVALID_PATH);
    } else {
        absolute = format!("/{raw}");
        &absolute
    };
    if name.contains('\\') {
        return Ok(web::NO_RESOURCE);
    }
    let Some(path) = canonical(name) else {
        return Ok(web::REJECTED_PATH);
    };
    let catalogue = &caller.data().resources;
    let key = if path == "/" {
        "/"
    } else {
        path.trim_end_matches('/')
    };
    let Some(&id) = catalogue.paths.get(key) else {
        return Ok(web::NO_RESOURCE);
    };
    if path.ends_with('/') && catalogue.entry(id).is_some_and(|entry| entry.range.0 >= 0) {
        return Ok(catalogue
            .alternates
            .get(key)
            .copied()
            .flatten()
            .unwrap_or(web::NO_RESOURCE));
    }
    Ok(id)
}

fn canonical(path: &str) -> Option<std::borrow::Cow<'_, str>> {
    if !path.starts_with('/') {
        return None;
    }
    // ServletContext takes a literal path. Quote URL delimiters before
    // reusing the request normalizer for dot segments and duplicate slashes.
    if path.contains(['%', ';', '?', '#']) {
        let escaped = web::context_path(path);
        return servlet_path::canonical(&escaped).map(|p| std::borrow::Cow::Owned(p.into_owned()));
    }
    servlet_path::canonical(path)
}

fn text(
    mut caller: Caller<'_, Host>,
    id: i32,
    field: i32,
    input: Option<GuestArray>,
    chars: GuestArray,
) -> wasmtime::Result<Option<GuestArray>> {
    let input = input
        .as_ref()
        .map(|raw| string(&mut caller, raw))
        .transpose()?;
    let host = caller.data();
    let entry = host.resources.entry(id);
    let value = match field {
        web::ADDRESS | web::ENTRY_PATH => entry.map(|entry| {
            let mut path = std::borrow::Cow::Borrowed(entry.path.as_ref());
            if entry.range.0 < 0 && !path.ends_with('/') {
                path.to_mut().push('/');
            }
            let origin = host
                .routing
                .web
                .as_ref()
                .and_then(|web| web.origins.get(path.as_ref()));
            let mut address = if let Some(archive) = origin {
                web::resource_address(
                    Some(archive),
                    &format!("{}{}", web::WEB_RESOURCES, &path[1..]),
                )
            } else {
                web::resource_address(None, &path[1..])
            };
            if field == web::ENTRY_PATH {
                address.split_off(4)
            } else {
                address
            }
        }),
        web::MIME_TYPE => host.routing.web.as_ref().and_then(|web| {
            let path = input
                .as_deref()
                .or_else(|| entry.map(|entry| entry.path.as_ref()))?;
            let mime = web.mime_type(path);
            (!mime.is_empty()).then(|| mime.to_owned())
        }),
        _ => None,
    };
    value
        .map(|text| char_array(&mut caller, &chars, text.encode_utf16()))
        .transpose()
}

fn paths(
    mut caller: Caller<'_, Host>,
    raw: Option<GuestArray>,
    chars: GuestArray,
    string_type: Rooted<StructRef>,
    array_type: GuestArray,
) -> wasmtime::Result<(i32, Option<GuestArray>)> {
    let Some(raw) = raw else {
        return Ok((web::NO_RESOURCE, None));
    };
    let raw = string(&mut caller, &raw)?;
    if raw.starts_with('/') && raw.contains('\\') {
        return Ok((web::NO_RESOURCE, None));
    }
    let Some(path) = canonical(&raw) else {
        return Ok((web::INVALID_PATH, None));
    };
    let children = caller.data().resources.children(&path);
    if children.is_empty() {
        return Ok((web::NO_RESOURCE, None));
    }
    let string_type = string_type.ty(&caller)?;
    let array_type = array_type.ty(&caller)?;
    let strings = PayloadAllocator::new(&mut caller, string_type);
    let arrays = ArrayRefPre::new(&mut caller, array_type);
    let mut values = Vec::with_capacity(children.len());
    let char_type = chars.ty(&caller)?;
    let char_arrays = ArrayRefPre::new(&mut caller, char_type);
    let mut units = Vec::new();
    for (child, directory) in children {
        units.clear();
        units.extend(child.encode_utf16());
        if directory {
            units.push(u16::from(b'/'));
        }
        let text = ArrayRef::new_from_i16_slice(&mut caller, &char_arrays, &units)?;
        let value = PayloadAllocator::allocate(
            &mut caller,
            &strings,
            &[Val::AnyRef(Some(text.to_anyref().into()))],
        )?;
        values.push(Val::AnyRef(Some(value.to_anyref().into())));
    }
    Ok((
        web::NO_RESOURCE,
        Some(ArrayRef::new_fixed(&mut caller, &arrays, &values)?),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listing_skips_subtrees_without_losing_siblings() -> anyhow::Result<()> {
        let mut catalogue = Catalogue::default();
        for dir in ["/", "/lib", "/lib/sub", "/日本語"] {
            catalogue.insert(Arc::from(dir), (-1, 0), None)?;
        }
        for file in [
            "/lib.txt",
            "/lib/sub/item",
            "/lib/sub0",
            "/lib0",
            "/日本語/😀",
            "/日本語0",
            "/legacy/missing-parent/item",
        ] {
            catalogue.insert(Arc::from(file), (0, 1), None)?;
        }
        catalogue.alternates.insert("/lib".into(), None);
        let list = |prefix| {
            catalogue
                .children(prefix)
                .into_iter()
                .map(|(name, dir)| {
                    if dir {
                        format!("{name}/")
                    } else {
                        name.to_string()
                    }
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            list("/"),
            ["/lib", "/lib/", "/lib.txt", "/lib0", "/日本語/", "/日本語0"]
        );
        assert_eq!(list("/lib"), ["/lib/sub/", "/lib/sub0"]);
        assert_eq!(list("/lib/"), list("/lib"));
        assert_eq!(list("/lib/sub/"), ["/lib/sub/item"]);
        assert_eq!(list("/日本語/"), ["/日本語/😀"]);
        assert_eq!(
            list("/legacy/missing-parent"),
            ["/legacy/missing-parent/item"]
        );
        assert!(list("/legacy").is_empty());
        assert!(list("/lib0").is_empty());
        Ok(())
    }
}
