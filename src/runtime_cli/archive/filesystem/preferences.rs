//! Linux FileSystemPreferences layout, confined to guest mounts. Wasm owns
//! live nodes and listeners. Buffer only unsaved edits and unread external changes.
use super::super::{
    properties::{as_guest, string_units},
    structured::{read_map, write_map},
};
use super::*;
use unjw_crypto::base64;
use std::collections::BTreeMap;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicI32, Ordering},
    mpsc,
};
use std::thread::JoinHandle;

type Text = Vec<u16>;
type Entries = Vec<(Text, Text)>;
type Delta = BTreeMap<Text, Option<Text>>;
type Io<T> = std::result::Result<T, ErrorCode>;

#[derive(Default)]
pub(in crate::runtime_cli::archive) struct Store {
    roots: [Option<String>; 2],
    shared: Option<Arc<Shared>>,
    timer: Option<(mpsc::Sender<()>, JoinHandle<()>)>,
    interval: Option<Duration>,
}

#[derive(Default)]
struct Shared {
    nodes: Mutex<BTreeMap<String, Node>>,
    epoch: AtomicI32,
}

struct Node {
    dir: Location,
    file: Location,
    tmp: Location,
    #[cfg(target_os = "linux")]
    lock: Io<Location>,
    pending: Option<Delta>,
    stamp: Option<(u64, u32, u64)>,
    refreshed: Option<Entries>,
}

impl Store {
    fn stop(&mut self) {
        if let Some((stop, handle)) = self.timer.take() {
            drop(stop);
            let _ = handle.join();
        }
    }

    fn start(&mut self) -> Io<()> {
        if self.timer.is_some() {
            return Ok(());
        }
        let interval = self.interval.unwrap_or(Duration::from_secs(30));
        let shared = self.shared.get_or_insert_with(Default::default).clone();
        let (stop, wait) = mpsc::channel();
        let handle = std::thread::Builder::new()
            .name("preferences-sync".into())
            .spawn(move || {
                while let Err(mpsc::RecvTimeoutError::Timeout) = wait.recv_timeout(interval) {
                    let Ok(mut nodes) = shared.nodes.lock() else {
                        break;
                    };
                    let mut changed = false;
                    for node in nodes.values_mut() {
                        if node.pending.is_none() && node.stamp == node.stamp() {
                            continue;
                        }
                        if let Ok((entries, 1)) = node.read(4) {
                            node.refreshed = Some(entries);
                            changed = true;
                        }
                    }
                    if changed {
                        shared.epoch.fetch_add(1, Ordering::Release);
                    }
                }
            })
            .map_err(|_| ErrorCode::Io)?;
        self.timer = Some((stop, handle));
        Ok(())
    }
}

impl Drop for Store {
    fn drop(&mut self) {
        self.stop();
    }
}

const ALT: &[u8; 64] = b"!\"#$%&'(),-.:;<>@[]^`_{|}~abcdefghijklmnopqrstuvwxyz0123456789+?";
const BASIC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn encode(name: &[u16]) -> String {
    if name
        .iter()
        .all(|&ch| (32..127).contains(&ch) && !matches!(ch, 46 | 47 | 95))
    {
        return name.iter().map(|&ch| ch as u8 as char).collect();
    }
    let bytes: Vec<_> = name.iter().flat_map(|ch| ch.to_be_bytes()).collect();
    let mut text = String::from("_");
    for b in base64::encode_block(&bytes).bytes() {
        text.push(match b {
            b'A'..=b'Z' => ALT[(b - b'A') as usize],
            b'/' => b'?',
            _ => b,
        } as char);
    }
    text
}

fn decode(dir: &str) -> Option<Text> {
    let name: Text = if let Some(rest) = dir.strip_prefix('_') {
        let mut standard = String::new();
        for b in rest.bytes() {
            standard.push(if b == b'=' {
                '='
            } else {
                BASIC[ALT.iter().position(|&ch| ch == b)?] as char
            });
        }
        let raw = base64::decode_block(&standard).ok()?;
        raw.chunks_exact(2)
            .map(|p| u16::from_be_bytes([p[0], p[1]]))
            .collect()
    } else {
        dir.encode_utf16().collect()
    };
    // Ignore unrelated directories and non-canonical forms, including
    // encoded slashes that would otherwise create a different guest path.
    (!name.is_empty() && name.len() <= 80 && !name.contains(&47) && encode(&name) == dir)
        .then_some(name)
}

fn location(r: &Runtime, path: &str) -> Io<Location> {
    Location::resolve(r, &path.encode_utf16().collect::<Vec<_>>(), 25).ok_or(ErrorCode::Access)
}

fn root(r: &Runtime, user: bool) -> String {
    let p = &r.properties;
    if user {
        if let Some(base) = p
            .get("java.util.prefs.userRoot")
            .or_else(|| p.get("user.home"))
        {
            return format!("{base}/.java/.userPrefs");
        }
    } else {
        // path() creates missing roots inside the granted mounts. Only the
        // default system location may fall back to java.home.
        if let Some(base) = p.get("java.util.prefs.systemRoot") {
            return format!("{base}/.systemPrefs");
        }
        let dir = "/etc/.java/.systemPrefs".to_owned();
        if location(r, &dir).is_ok_and(|d| d.attribute(attribute::IS_DIRECTORY) != 0) {
            return dir;
        }
        if let Some(home) = p.get("java.home") {
            return format!("{home}/.systemPrefs");
        }
    }
    // File(null, child) is relative to the Java working directory. Resolve
    // it only when the guest has been granted access to that location.
    let child = if user {
        ".java/.userPrefs"
    } else {
        ".systemPrefs"
    };
    if location(r, child).is_ok() {
        child.to_owned()
    } else {
        String::new()
    }
}

fn path(r: &mut Runtime, user: i32, path: Text) -> Option<String> {
    r.preferences.interval.get_or_insert_with(|| {
        let seconds = r
            .properties
            .get("java.util.prefs.syncInterval")
            .and_then(|s| super::super::http::proxy::decode_number(s, 25))
            .unwrap_or(30)
            .max(1);
        Duration::from_secs(seconds as u64)
    });
    let i = usize::from(user != 0);
    if r.preferences.roots[i].is_none() {
        let root = root(r, i != 0);
        if !root.is_empty()
            && let Ok(dir) = location(r, &root)
            && matches!(is_dir(&dir), Ok(false))
            && dir.clone().mutate(None, 0, mutation::MKDIRS) != 0
        {
            attributes::set_mode(dir, if i != 0 { 0o700 } else { 0o755 });
        }
        r.preferences.roots[i] = Some(root);
    }
    let mut dir = r.preferences.roots[i].as_ref()?.clone();
    if dir.is_empty() {
        return None;
    }
    for part in path.split(|&c| c == 47).filter(|s| !s.is_empty()) {
        dir.push('/');
        dir.push_str(&encode(part));
    }
    Some(dir)
}

fn is_dir(dir: &Location) -> Io<bool> {
    match dir.clone().stat(false) {
        Ok(stat) if stat.type_ == DescriptorType::Directory => Ok(true),
        Err(e) if e.downcast_ref() == Some(&ErrorCode::NoEntry) => Ok(false),
        _ => Err(ErrorCode::Access),
    }
}

// Keep the descriptor alive through the entire read/merge/rename operation.
// Linux OFD locks conflict with the POSIX record locks used by OpenJDK.
#[cfg(target_os = "linux")]
fn lock_path(r: &Runtime, dir: &str) -> Io<Location> {
    let (i, root) = r
        .preferences
        .roots
        .iter()
        .enumerate()
        .filter_map(|(i, v)| Some((i, v.as_deref()?)))
        .filter(|(_, root)| {
            !root.is_empty()
                && (dir == *root || dir.strip_prefix(*root).is_some_and(|s| s.starts_with('/')))
        })
        .max_by_key(|(_, root)| root.len())
        .ok_or(ErrorCode::Access)?;
    let name = if i == 0 {
        ".system.lock".to_string()
    } else {
        let user = r.properties.get("user.name").map_or("null", String::as_str);
        if user.contains('/') {
            return Err(ErrorCode::Access);
        }
        format!(".user.lock.{user}")
    };
    location(r, &format!("{root}/{name}"))
}

#[cfg(target_os = "linux")]
fn lock(
    path: Location,
) -> Io<(
    crate::runtime_cli::file_locks::Locks,
    wasmtime_wasi::filesystem::File,
)> {
    use crate::runtime_cli::file_locks::Locks;
    use abi::filesystem::output as flags;
    use unjw::wasm::nio_file_abi;

    let opened = in_tokio(output::OpenedFile::open(
        path,
        flags::CREATE | flags::NOFOLLOW,
    ))?;
    let Descriptor::File(file) = opened.take()? else {
        return Err(ErrorCode::Access);
    };
    let mut locks = Locks::default();
    for delay in [0, 50, 100, 200, 400] {
        if delay != 0 {
            std::thread::sleep(Duration::from_millis(delay));
        }
        match locks.try_lock(&file, 0, i64::MAX, false) {
            nio_file_abi::LOCKED => return Ok((locks, file)),
            nio_file_abi::NO_LOCK | nio_file_abi::LOCK_INTERRUPTED => {}
            _ => break,
        }
    }
    Err(ErrorCode::Access)
}

impl Node {
    fn new(r: &Runtime, dir: &str) -> Io<Self> {
        Ok(Self {
            dir: location(r, dir)?,
            file: location(r, &format!("{dir}/prefs.xml"))?,
            tmp: location(r, &format!("{dir}/prefs.tmp"))?,
            #[cfg(target_os = "linux")]
            lock: lock_path(r, dir),
            pending: None,
            stamp: None,
            refreshed: None,
        })
    }

    fn stamp(&self) -> Option<(u64, u32, u64)> {
        let stat = self.file.clone().stat(true).ok()?;
        let t = stat.data_modification_timestamp?;
        Some((t.seconds, t.nanoseconds, stat.size))
    }

    fn save(&self, entries: &Entries) -> Io<()> {
        let file = self.file.clone();
        let tmp = self.tmp.clone();
        output::write_new(tmp.clone(), write_map(entries))?;
        if tmp.clone().mutate(Some(file), 0, mutation::RENAME) == 0 {
            tmp.mutate(None, 0, mutation::DELETE);
            return Err(ErrorCode::Io);
        }
        Ok(())
    }

    fn read(&mut self, op: i32) -> Io<(Entries, i32)> {
        #[cfg(target_os = "linux")]
        let _guard = (matches!(op, 1 | 4) && self.pending.is_some())
            .then(|| lock(self.lock.clone()?))
            .transpose()?;
        let node = self.dir.clone();
        let exists = is_dir(&node)?;
        if op == 2 {
            let mut entries = Vec::new();
            if exists {
                for item in node.typed_entries()? {
                    if item.type_ == DescriptorType::Directory
                        && let Some(name) = decode(&item.name)
                    {
                        entries.push((name, Vec::new()));
                    }
                }
            }
            return Ok((entries, 1));
        }
        if !exists && op == 0 {
            self.pending.get_or_insert_with(Delta::new);
            return Ok((vec![], 0));
        }
        // Record the stamp before reading. A concurrent rename then causes
        // another read on the next tick instead of hiding the newer version.
        let stamp = self.stamp();
        let mut map = BTreeMap::new();
        if exists {
            match read_location(self.file.clone()) {
                Ok(bytes) => map.extend(read_map(&bytes).map_err(|_| ErrorCode::Io)?),
                Err(ErrorCode::NoEntry) => {}
                Err(e) => return Err(e),
            }
        }
        if matches!(op, 1 | 4)
            && let Some(delta) = &self.pending
        {
            if !exists && node.mutate(None, 0, mutation::MKDIRS) == 0 {
                return Err(ErrorCode::Io);
            }
            merge(&mut map, delta);
            let entries = map.into_iter().collect();
            self.save(&entries)?;
            self.pending = None;
            // A purely local periodic commit is already visible in Wasm.
            let publish = op != 4 || self.refreshed.is_some() || stamp != self.stamp;
            self.stamp = self.stamp();
            return Ok((entries, i32::from(publish)));
        }
        self.stamp = stamp;
        Ok((map.into_iter().collect(), 1))
    }

    fn consume(&mut self) -> (Entries, i32) {
        let Some(entries) = self.refreshed.take() else {
            return (vec![], 0);
        };
        // A put/remove following the tick must win over that snapshot.
        if let Some(delta) = &self.pending {
            let mut map = entries.into_iter().collect();
            merge(&mut map, delta);
            return (map.into_iter().collect(), 1);
        }
        (entries, 1)
    }

    fn remove(&self) -> Io<()> {
        let node = self.dir.clone();
        if is_dir(&node)? {
            #[cfg(target_os = "linux")]
            let _guard = lock(self.lock.clone()?)?;
            let file = self.file.clone();
            if file.clone().stat(false).is_ok() && file.mutate(None, 0, mutation::DELETE) == 0 {
                return Err(ErrorCode::Io);
            }
            if node.mutate(None, 0, mutation::DELETE) == 0 {
                return Err(ErrorCode::Io);
            }
        }
        Ok(())
    }
}

fn merge(map: &mut BTreeMap<Text, Text>, delta: &Delta) {
    for (key, value) in delta {
        if let Some(value) = value {
            map.insert(key.clone(), value.clone());
        } else {
            map.remove(key);
        }
    }
}

fn access<T>(
    r: &mut Runtime,
    dir: String,
    remove: bool,
    f: impl FnOnce(&mut Node) -> Io<T>,
) -> Io<T> {
    let shared = r
        .preferences
        .shared
        .get_or_insert_with(Default::default)
        .clone();
    let mut nodes = shared.nodes.lock().map_err(|_| ErrorCode::Io)?;
    if !nodes.contains_key(&dir) {
        let node = Node::new(r, &dir)?;
        r.preferences.start()?;
        nodes.insert(dir.clone(), node);
    }
    let result = f(nodes.get_mut(&dir).unwrap())?;
    if remove {
        nodes.remove(&dir);
    }
    Ok(result)
}

pub(super) fn flush_pending(r: &mut Runtime) {
    r.preferences.stop();
    if let Some(shared) = &r.preferences.shared
        && let Ok(mut nodes) = shared.nodes.lock()
    {
        for node in nodes.values_mut().filter(|node| node.pending.is_some()) {
            let _ = node.read(1);
        }
    }
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::PreferencesEpoch.name(),
        move |mut caller: Caller<'_, T>| {
            runtime(caller.data_mut())
                .preferences
                .shared
                .as_ref()
                .map_or(0, |s| s.epoch.load(Ordering::Acquire))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::PreferencesRead.name(),
        move |mut caller: Caller<'_, T>,
              name: Rooted<StructRef>,
              user: i32,
              op: i32,
              string: Rooted<StructRef>,
              chars: GuestArray,
              result: GuestArray|
              -> Result<(GuestArray, i32)> {
            let name = string_units(&mut caller, &Val::AnyRef(Some(name.to_anyref().into())))?;
            let r = runtime(caller.data_mut());
            let Some(dir) = path(r, user, name) else {
                return Ok((result, 0));
            };
            let (entries, status) = access(r, dir, false, |node| {
                if op == 3 {
                    return Ok(node.consume());
                }
                let result = node.read(op)?;
                if op != 2 {
                    node.refreshed = None;
                }
                Ok(result)
            })
            .unwrap_or_else(|_| (vec![], -1));
            Ok((
                as_guest(&mut caller, &chars, &string, result, entries)?,
                status,
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::PreferencesChange.name(),
        move |mut caller: Caller<'_, T>,
              name: Rooted<StructRef>,
              user: i32,
              key: Option<Rooted<StructRef>>,
              value: Option<Rooted<StructRef>>|
              -> Result<i32> {
            let mut text =
                |s: Rooted<StructRef>| string_units(&mut caller, &Val::AnyRef(Some(s.to_anyref().into())));
            let name = text(name)?;
            let key = key.map(&mut text).transpose()?;
            let value = value.map(text).transpose()?;
            let r = runtime(caller.data_mut());
            let Some(dir) = path(r, user, name) else {
                return Ok(0);
            };
            Ok(i32::from(
                access(r, dir, key.is_none(), |node| {
                    if let Some(key) = key {
                        node.pending
                            .get_or_insert_with(Delta::new)
                            .insert(key, value);
                        Ok(())
                    } else {
                        node.remove()
                    }
                })
                .is_err(),
            ))
        },
    )?;
    Ok(())
}
