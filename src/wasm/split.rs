//! Opt-in partitioning of a single linked Java program into core Wasm modules.
mod emit;
use crate::java::binary_archive::BinaryArchive;
use anyhow::{Context, Result, ensure};
use unjw_crypto::sha256;
use serde::{Deserialize, Serialize};
use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap, HashSet},
    io::{Read, Seek},
};

pub const SECTION: &str = "unjw.split.v1";
pub const PACK: &str = "unjw.split.resources.v1";
pub const HOST: &str = "unjw.split.host.v1";
pub const TABLE: &str = "unjw.split.table.v1";

#[derive(Serialize, Deserialize, Debug)]
pub struct Source {
    pub path: String,
    pub sha256: String,
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct Part {
    pub name: String,
    pub sources: Vec<Source>,
    pub functions: usize,
    pub resource_blocks: usize,
    pub sha256: String,
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct Manifest {
    pub modules: Vec<Part>,
}

pub fn digest(bytes: &[u8]) -> Result<String> {
    Ok(hex_digest(&sha256(bytes)?))
}

fn hex_digest(hash: &[u8; 32]) -> String {
    use std::fmt::Write;
    let mut hex = String::with_capacity(64);
    for byte in hash {
        write!(hex, "{byte:02x}").unwrap();
    }
    hex
}

#[derive(Default)]
pub struct Plan {
    manifest: Manifest,
    units: HashMap<usize, usize>,
    resources: HashMap<[u8; 32], usize>,
    paths: HashMap<String, usize>,
    blocks: Vec<usize>,
    functions: BTreeMap<u32, usize>,
    literals: HashSet<u32>,
}

pub struct Output {
    pub main: Vec<u8>,
    pub manifest: Manifest,
    pub libraries: Vec<Vec<u8>>,
}

fn matches(pattern: &str, text: &str) -> bool {
    let mut pieces = pattern.split('*');
    let Some(mut rest) = text.strip_prefix(pieces.next().unwrap()) else {
        return false;
    };
    let Some(last) = pieces.next_back() else {
        return rest.is_empty();
    };
    let Some(head) = rest.strip_suffix(last) else {
        return false;
    };
    rest = head;
    for piece in pieces {
        let Some((_, tail)) = rest.split_once(piece) else {
            return false;
        };
        rest = tail;
    }
    true
}

impl Plan {
    pub fn select<R: Read + Seek>(archive: &BinaryArchive<R>, specs: &[String]) -> Result<Self> {
        let mut plan = Self::default();
        let mut groups = BTreeMap::<String, Vec<usize>>::new();
        let mut claimed = HashSet::new();
        for spec in specs {
            let (group, pattern) = spec
                .split_once('=')
                .map_or((None, spec.as_str()), |(g, p)| (Some(g), p));
            let hits = archive
                .units()
                .iter()
                .enumerate()
                .filter(|(id, u)| {
                    let basename = u.path.rsplit('/').next().unwrap();
                    basename.to_ascii_lowercase().ends_with(".jar")
                        && matches(
                            pattern,
                            if pattern.contains('/') {
                                &u.path
                            } else {
                                basename
                            },
                        )
                        && archive.dependency_bytes(*id).is_some()
                })
                .collect::<Vec<_>>();
            ensure!(
                !hits.is_empty(),
                "--split-jar {spec}: no matching dependency JAR"
            );
            ensure!(
                hits.len() == 1 || pattern.contains('*'),
                "--split-jar {spec}: ambiguous JAR name, use the full archive path"
            );
            for (id, u) in hits {
                ensure!(
                    claimed.insert(id),
                    "JAR selected more than once: {}",
                    u.path
                );
                let file = u.path.rsplit('/').next().unwrap();
                let name = group.unwrap_or(&file[..file.len() - 4]);
                ensure!(
                    valid_name(name),
                    "invalid split module name {name:?}, use NAME=PATTERN"
                );
                let ids = groups.entry(name.to_owned()).or_default();
                ensure!(
                    group.is_some() || ids.is_empty(),
                    "duplicate split output {name}"
                );
                ids.push(id);
            }
        }
        for (name, ids) in groups {
            let owner = plan.manifest.modules.len() + 1;
            let mut part = Part {
                name,
                ..Default::default()
            };
            for id in ids {
                let path = archive.units()[id].path.clone();
                let bytes = archive.dependency_bytes(id).unwrap();
                plan.units.insert(id, owner);
                use super::archive_runtime::web;
                for key in [
                    path.clone(),
                    web::resource_address(None, &path),
                    web::resource_address(Some(&path), ""),
                    web::nested_resource_address(&path, ""),
                ] {
                    plan.paths.insert(key, owner);
                }
                let hash = sha256(&bytes)?;
                plan.resources.insert(hash, owner);
                part.sources.push(Source {
                    path,
                    sha256: hex_digest(&hash),
                });
            }
            plan.manifest.modules.push(part);
        }
        Ok(plan)
    }

    pub fn compile(self, compile: impl FnOnce() -> Result<Vec<u8>>) -> Result<Output> {
        // The linker runs synchronously. Scope collection to this invocation,
        // including early errors and unwinding, without changing normal builds.
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                ACTIVE.take();
            }
        }
        ensure!(!enabled(), "nested split compilation");
        ACTIVE.set(Some(self));
        let _reset = Reset;
        let bytes = compile()?;
        let plan = ACTIVE.take().context("missing split plan")?;
        emit::partition(&bytes, plan)
    }
}

pub fn valid_name(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('.')
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-+".contains(&b))
}

thread_local! {static ACTIVE:RefCell<Option<Plan>>=const{RefCell::new(None)};}
pub(crate) fn enabled() -> bool {
    ACTIVE.with_borrow(Option::is_some)
}
pub(crate) fn function(index: u32, unit: Option<usize>, literal: bool) {
    ACTIVE.with_borrow_mut(|slot| {
        if let Some(plan) = slot {
            if literal {
                plan.literals.insert(index);
            }
            if let Some(&owner) = unit.and_then(|u| plan.units.get(&u)) {
                plan.functions.insert(index, owner);
            }
        }
    });
}

impl Plan {
    fn path_owner(&self, name: &str) -> Option<usize> {
        // ServletContext uses absolute paths, ZIP entries use relative paths.
        self.paths
            .get(name.trim_start_matches('/'))
            .copied()
            .or_else(|| {
                let (prefix, _) = name.split_once("!/")?;
                self.paths.get(&name[..prefix.len() + 2]).copied()
            })
    }

    fn digest_owner(&self, digest: &[u8; 32]) -> usize {
        self.resources.get(digest).copied().unwrap_or(0)
    }
}

pub(crate) fn resource_owner(name: &str, bytes: &[u8]) -> Result<usize> {
    ACTIVE.with_borrow(|slot| {
        let Some(plan) = slot else { return Ok(0) };
        if let Some(owner) = plan.path_owner(name) {
            return Ok(owner);
        }
        Ok(plan.digest_owner(&sha256(bytes)?))
    })
}

// A rewritten nested JAR can be much larger than the resident ZIP buffer.
// Only read its contents when neither the path nor the URL identifies it.
pub(crate) fn archive_owner(name: &str, mut reader: impl Read) -> Result<usize> {
    ACTIVE.with_borrow(|slot| {
        let Some(plan) = slot else { return Ok(0) };
        if let Some(owner) = plan.path_owner(name) {
            return Ok(owner);
        }
        let mut digest = unjw_crypto::Sha256::new()?;
        let mut block = vec![0; 64 * 1024];
        loop {
            match reader.read(&mut block) {
                Ok(0) => break,
                Ok(n) => digest.update(&block[..n])?,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e.into()),
            }
        }
        Ok(plan.digest_owner(&digest.finish()?))
    })
}

pub(crate) fn mark_unit(unit: usize, hash: [u8; 32]) {
    ACTIVE.with_borrow_mut(|slot| {
        if let Some(plan) = slot
            && let Some(&owner) = plan.units.get(&unit)
        {
            plan.resources.entry(hash).or_insert(owner);
        }
    });
}

pub(crate) fn mark(owner: usize, hashes: &[[u8; 32]]) {
    if owner != 0 {
        ACTIVE.with_borrow_mut(|slot| {
            if let Some(plan) = slot {
                for hash in hashes {
                    plan.resources.entry(*hash).or_insert(owner);
                }
            }
        });
    }
}
pub(crate) fn blocks(hashes: &[[u8; 32]]) {
    ACTIVE.with_borrow_mut(|slot| {
        if let Some(plan) = slot {
            plan.blocks = hashes
                .iter()
                .map(|h| plan.resources.get(h).copied().unwrap_or(0))
                .collect();
        }
    });
}

// Keep block IDs and the shared classpath index stable, moving only records.
fn read_u32(bytes: &mut &[u8]) -> Result<u32> {
    let value = bytes
        .split_off(..4)
        .context("truncated split resource index")?;
    Ok(u32::from_le_bytes(value.try_into()?))
}
fn record<'a>(bytes: &mut &'a [u8]) -> Result<&'a [u8]> {
    let mut lengths = bytes.get(9..).context("truncated resource header")?;
    let size = read_u32(&mut lengths)? as usize;
    bytes
        .split_off(..size.checked_add(17).context("resource overflow")?)
        .context("truncated split record")
}
pub fn restore<'a>(mut main: &'a [u8], mut parts: Vec<&'a [u8]>) -> Result<Vec<u8>> {
    // Each record moves verbatim. Only the owner words disappear, so reserve
    // the exact final size before transferring this allocation to the store.
    let size = parts.iter().try_fold(main.len(), |n, part| {
        n.checked_add(part.len())
            .context("split resource size overflow")
    })?;
    let count = read_u32(&mut main)?;
    ensure!(
        count as usize <= main.len() / 4,
        "truncated resource owners"
    );
    let mut result = Vec::new();
    result.try_reserve_exact(size - count as usize * 4)?;
    result.extend(count.to_le_bytes());
    for _ in 0..count {
        let owner = read_u32(&mut main)? as usize;
        let source = if owner == 0 {
            &mut main
        } else {
            parts.get_mut(owner - 1).context("invalid resource owner")?
        };
        result.extend(record(source)?);
    }
    ensure!(
        parts.iter().all(|p| p.is_empty()),
        "extra split resource blocks"
    );
    result.extend(main);
    Ok(result)
}
