//! Snapshot-based WatchService for hosts without the Linux inotify backend.
//! Read through WASI descriptors only. A service owns one lazy host worker,
//! so changes can be queued even when Java is not calling poll().
use wasmtime::component::Resource;
use wasmtime_wasi::p2::bindings::filesystem::types::HostDirectoryEntryStream;
use super::super::{
    Descriptor, DescriptorFlags, DescriptorType, ErrorCode, Filesystem, HostDescriptor,
    OpenFlags, PathFlags, copy, in_tokio,
};
use super::{Event, Location, Queues, op, path_io};
use crate::runtime_cli::MutexExt;
use std::{
    collections::{BTreeSet, HashMap},
    sync::{Arc, Condvar, Mutex},
    thread,
    time::{Duration, Instant},
};

type Identity = (u64, u64);
type Entries = HashMap<String, Option<(u64, u32)>>;

fn status(error: wasmtime_wasi::p2::FsError) -> i32 {
    match error.downcast_ref() {
        Some(ErrorCode::NoEntry) => path_io::MISSING,
        Some(ErrorCode::NotDirectory) => path_io::NOT_DIRECTORY,
        Some(ErrorCode::Access | ErrorCode::NotPermitted) => path_io::DENIED,
        Some(ErrorCode::Loop) => path_io::SYMLINK_LOOP,
        _ => path_io::FAILED,
    }
}

async fn open_directory(
    fs: &mut Filesystem,
    location: Location,
) -> Result<(Resource<Descriptor>, Identity), i32> {
    let (root, path) = fs.location(location).map_err(|_| path_io::FAILED)?;
    let mut view = fs.view();
    let dir = view
        .open_at(
            root,
            PathFlags::SYMLINK_FOLLOW,
            path,
            OpenFlags::DIRECTORY,
            DescriptorFlags::READ,
        )
        .await
        .map_err(status)?;
    let id = view.metadata_hash(copy(&dir)).await.map_err(status)?;
    Ok((dir, (id.lower, id.upper)))
}

fn snapshot(location: Location, tree: bool) -> Result<(Identity, Entries), i32> {
    in_tokio(async {
        let mut fs = Filesystem::default();
        let (dir, identity) = open_directory(&mut fs, location).await?;
        Ok((identity, list(&mut fs, dir, tree).await?))
    })
}

async fn list(fs: &mut Filesystem, dir: Resource<Descriptor>, tree: bool) -> Result<Entries, i32> {
    let mut view = fs.view();
    let stream = view.read_directory(copy(&dir)).await.map_err(status)?;
    let mut entries = Entries::new();
    // Descend a component at a time, retaining descriptors only for
    // ancestors. Never resolve a child symlink as part of FILE_TREE.
    let mut stack = vec![(dir, stream, String::new())];
    while let Some((dir, stream, prefix)) = stack.last() {
        let Some(entry) = view
            .read_directory_entry(copy(stream))
            .await
            .map_err(status)?
        else {
            let (dir, stream, _) = stack.pop().unwrap();
            HostDirectoryEntryStream::drop(&mut view, stream).map_err(|_| path_io::FAILED)?;
            HostDescriptor::drop(&mut view, dir).map_err(|_| path_io::FAILED)?;
            continue;
        };
        let Ok(stat) = view
            .stat_at(copy(dir), PathFlags::empty(), entry.name.clone())
            .await
        else {
            // A child can disappear between readdir and stat.
            continue;
        };
        let modified = stat
            .data_modification_timestamp
            .map(|t| (t.seconds, t.nanoseconds));
        let name = if prefix.is_empty() {
            entry.name.clone()
        } else {
            format!("{prefix}/{}", entry.name)
        };
        if tree && stat.type_ == DescriptorType::Directory {
            match view
                .open_at(
                    copy(dir),
                    PathFlags::empty(),
                    entry.name,
                    OpenFlags::DIRECTORY,
                    DescriptorFlags::READ,
                )
                .await
            {
                Ok(child) => {
                    let child_stream = view.read_directory(copy(&child)).await.map_err(status)?;
                    stack.push((child, child_stream, name.clone()));
                }
                Err(e)
                    if matches!(
                        e.downcast_ref(),
                        Some(ErrorCode::NoEntry | ErrorCode::NotDirectory | ErrorCode::Loop)
                    ) =>
                {
                    continue;
                }
                Err(e) => return Err(status(e)),
            }
        }
        entries.insert(name, modified);
    }
    Ok(entries)
}

struct Registration {
    location: Location,
    identity: Identity,
    entries: Entries,
    mask: i32,
    due: Instant,
    interval: Duration,
}

#[derive(Default)]
struct State {
    closed: bool,
    queues: Queues,
    watches: HashMap<i32, Registration>,
    // Keep exactly one deadline per registered key, including during I/O.
    deadlines: BTreeSet<(Instant, i32)>,
    last: i32,
}

impl State {
    fn cancel(&mut self, id: i32) {
        if let Some(watch) = self.watches.remove(&id) {
            self.deadlines.remove(&(watch.due, id));
        }
    }

    fn update(&mut self, id: i32, result: Result<(Identity, Entries), i32>) {
        let Some(watch) = self.watches.get_mut(&id) else {
            return;
        };
        let Ok((identity, entries)) = result else {
            self.cancel(id);
            self.queues.signal(id, 0, None);
            return;
        };
        if identity != watch.identity {
            // A replacement directory at the same path is not the registered one.
            self.cancel(id);
            self.queues.signal(id, 0, None);
            return;
        }
        let mut old = std::mem::replace(&mut watch.entries, entries);
        for (name, timestamp) in &watch.entries {
            let kind = match old.remove(name) {
                None if watch.mask & op::CREATE != 0 => op::CREATE,
                Some(previous) if previous == *timestamp => continue,
                // Like PollingWatchService, report a new file as modified
                // when MODIFY alone was requested.
                _ if watch.mask & op::MODIFY != 0 => op::MODIFY,
                _ => continue,
            };
            self.queues.signal(id, kind, Some(name.clone()));
        }
        if watch.mask & op::DELETE != 0 {
            for name in old.into_keys() {
                self.queues.signal(id, op::DELETE, Some(name));
            }
        }
    }
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    wake: Condvar,
}

impl Shared {
    fn run(&self) {
        let mut state = self.state.lock_unpoisoned();
        while !state.closed {
            let Some(&(due, id)) = state.deadlines.first() else {
                state = self.wake.wait(state).unwrap_or_else(|e| e.into_inner());
                continue;
            };
            let now = Instant::now();
            if due > now {
                let wait = due - now;
                state = self
                    .wake
                    .wait_timeout(state, wait)
                    .unwrap_or_else(|e| e.into_inner())
                    .0;
                continue;
            }
            let watch = &state.watches[&id];
            let location = watch.location.clone();
            let tree = watch.mask & op::FILE_TREE != 0;
            drop(state);
            let result = snapshot(location, tree);
            state = self.state.lock_unpoisoned();
            // Cancellation, close and re-registration may race with I/O.
            if let Some(watch) = state.watches.get_mut(&id)
                && watch.due == due
            {
                let next = now + watch.interval;
                watch.due = next;
                state.deadlines.remove(&(due, id));
                state.deadlines.insert((next, id));
                state.update(id, result);
            }
        }
    }
}

pub(super) struct Service {
    shared: Arc<Shared>,
    worker: Option<thread::JoinHandle<()>>,
    interval: Duration,
}

impl Service {
    pub(super) fn new() -> Option<Self> {
        Some(Self {
            shared: Arc::default(),
            worker: None,
            interval: Duration::from_secs(2),
        })
    }

    pub(super) fn register(
        &mut self,
        location: Location,
        mask: i32,
        limit: usize,
    ) -> Result<i32, i32> {
        let mut fs = Filesystem::default();
        let (dir, identity) = in_tokio(open_directory(&mut fs, location.clone()))?;
        let mut state = self.shared.state.lock_unpoisoned();
        if state.closed {
            return Err(-op::REGISTER_CLOSED);
        }
        // Keep the previous baseline for unchanged coverage. In particular,
        // a change since the last poll must still be visible after registration.
        let existing = state
            .watches
            .iter()
            .find_map(|(&id, w)| (w.identity == identity).then_some(id));
        let tree = mask & op::FILE_TREE != 0;
        let mut entries = None;
        if existing.is_none_or(|id| (state.watches[&id].mask ^ mask) & op::FILE_TREE != 0) {
            // A large recursive listing must not block delivery on other keys.
            drop(state);
            entries = Some(in_tokio(list(&mut fs, dir, tree))?);
            state = self.shared.state.lock_unpoisoned();
        }
        if self.worker.is_none() {
            let shared = self.shared.clone();
            self.worker = Some(
                thread::Builder::new()
                    .name("unjw-watch".into())
                    .spawn(move || shared.run())
                    .map_err(|_| path_io::FAILED)?,
            );
        }
        // The Windows provider accepts sensitivity hints but ignores them.
        let interval = match mask & (op::POLL_LOW | op::POLL_MEDIUM) {
            _ if cfg!(windows) => self.interval,
            op::POLL_LOW => Duration::from_secs(30),
            op::POLL_MEDIUM => Duration::from_secs(10),
            _ => self.interval,
        };
        let due = Instant::now() + interval;
        if let Some(id) = existing
            && let Some(watch) = state.watches.get_mut(&id)
        {
            if let Some(entries) = entries {
                // Changing recursion preserves the key and pending events,
                // but existing descendants are not new creations/deletions.
                watch.entries = entries;
                watch.location = location;
            }
            watch.mask = mask;
            watch.interval = interval;
            let previous = std::mem::replace(&mut watch.due, due);
            state.deadlines.remove(&(previous, id));
            state.deadlines.insert((due, id));
            self.shared.wake.notify_one();
            return Ok(id);
        }
        state.last = state.last.checked_add(1).ok_or(path_io::FAILED)?;
        let id = state.last;
        state.queues.register(id, limit);
        state.deadlines.insert((due, id));
        state.watches.insert(
            id,
            Registration {
                location,
                identity,
                entries: entries.expect("new watch requires a baseline"),
                mask,
                interval,
                due,
            },
        );
        self.shared.wake.notify_one();
        Ok(id)
    }

    pub(super) fn action(&mut self, id: i32, action: i32) -> i32 {
        let mut state = self.shared.state.lock_unpoisoned();
        if state.closed {
            // Windows uses native-provider ordering. Elsewhere an invalid
            // modifier wins, then WatchRegister checks closure unconditionally.
            if !cfg!(windows) && action == op::CHECK_OPEN && id == op::BEFORE_MODIFIERS {
                return 0;
            }
            return if matches!(action, op::POLL | op::CHECK_OPEN) {
                op::CLOSED
            } else {
                0
            };
        }
        match action {
            op::CHECK_OPEN => return 0,
            op::SUPPORTS_TREE => return i32::from(cfg!(windows)),
            op::CLOSE => {
                state.closed = true;
                state.watches.clear();
                state.deadlines.clear();
                self.shared.wake.notify_one();
            }
            op::CANCEL => {
                state.cancel(id);
                self.shared.wake.notify_one();
            }
            _ => {}
        }
        state.queues.action(id, action)
    }

    pub(super) fn next(&mut self, id: i32) -> Option<Event> {
        self.shared.state.lock_unpoisoned().queues.next(id)
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        self.action(0, op::CLOSE);
    }
}

#[cfg(all(test, any(unix, windows)))]
mod tests {
    use super::*;
    #[cfg(unix)]
    use std::os::unix::fs::symlink;
    use std::{fs, path::Path};
    use wasmtime_wasi::{FsPerms, OpenMode, filesystem::Dir};

    fn location(base: &Path, path: &str) -> Location {
        let mut options = fs::File::options();
        options.read(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_BACKUP_SEMANTICS;
            options.custom_flags(FILE_FLAG_BACKUP_SEMANTICS);
        }
        Location {
            dir: Dir::new(
                options.open(base).unwrap(),
                FsPerms::ReadOnly,
                OpenMode::READ,
                true,
            ),
            path: path.into(),
        }
    }

    fn wait_key(service: &mut Service, id: i32) {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let next = service.action(0, op::POLL);
            if next != 0 {
                assert_eq!(next, id);
                return;
            }
            assert!(Instant::now() < deadline, "watch did not signal");
            thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn polling_short_lived_changes_and_notification_delay() {
        let root = tempfile::tempdir().unwrap();
        let base = root.path();
        let stable = base.join("stable");
        let timestamp = std::time::UNIX_EPOCH + Duration::from_secs(3600);
        let write = |bytes: &[u8]| {
            fs::write(&stable, bytes).unwrap();
            fs::File::options()
                .write(true)
                .open(&stable)
                .unwrap()
                .set_modified(timestamp)
                .unwrap();
        };
        write(b"old");
        let loc = location(base, ".");
        let mut service = Service::new().unwrap();
        let mask = op::CREATE | op::MODIFY | op::DELETE;
        let id = service.register(loc.clone(), mask, 10).unwrap();
        let due = service.shared.state.lock_unpoisoned().watches[&id].due;
        // The first complete scan cannot start before the registered deadline.
        // Verify that all three operations fit in this particular blind interval.
        let transient = base.join("transient");
        fs::write(&transient, b"x").unwrap();
        fs::remove_file(transient).unwrap();
        write(b"new");
        let start = Instant::now();
        fs::write(base.join("persistent"), b"x").unwrap();
        assert!(Instant::now() < due, "test setup missed the first scan");
        assert_eq!(service.action(0, op::POLL), 0);
        wait_key(&mut service, id);
        let observed = Instant::now();
        assert!(observed >= due);
        eprintln!(
            "watch delay {:?}, after deadline {:?}",
            observed - start,
            observed - due
        );
        let event = service.next(id).unwrap();
        assert_eq!(
            (event.kind, event.name.as_deref()),
            (op::CREATE, Some("persistent"))
        );
        assert!(service.next(id).is_none());
        service.action(0, op::CLOSE);
        service.worker.take().unwrap().join().unwrap();
    }

    #[test]
    fn polling_modifiers_and_deadlines() {
        let root = tempfile::tempdir().unwrap();
        let mut service = Service::new().unwrap();
        assert_eq!(
            service.action(0, op::SUPPORTS_TREE),
            i32::from(cfg!(windows))
        );
        let loc = location(root.path(), ".");
        let id = service.register(loc.clone(), op::CREATE, 10).unwrap();
        assert_eq!(service.action(op::BEFORE_MODIFIERS, op::CHECK_OPEN), 0);
        for (hint, seconds) in [(op::POLL_LOW, 30), (op::POLL_MEDIUM, 10), (0, 2)] {
            assert_eq!(service.register(loc.clone(), op::CREATE | hint, 10), Ok(id));
            let state = service.shared.state.lock_unpoisoned();
            let watch = &state.watches[&id];
            let expected = if cfg!(windows) { 2 } else { seconds };
            assert_eq!(watch.interval, Duration::from_secs(expected));
            assert_eq!(state.deadlines.len(), 1);
            assert!(state.deadlines.contains(&(watch.due, id)));
        }
        service.action(0, op::CLOSE);
        service.worker.take().unwrap().join().unwrap();
    }

    #[test]
    fn polling_directory_identity_and_lifetime() {
        let root = tempfile::tempdir().unwrap();
        let base = root.path();
        let dir = base.join("watched");
        fs::create_dir(&dir).unwrap();
        #[cfg(unix)]
        symlink("watched", base.join("alias")).unwrap();
        let mut service = Service::new().unwrap();
        service.interval = Duration::from_millis(25);
        let mask = op::CREATE | op::MODIFY | op::DELETE;
        let id = service
            .register(location(base, "watched"), mask, 10)
            .unwrap();
        #[cfg(unix)]
        assert_eq!(service.register(location(base, "alias"), mask, 10), Ok(id));
        assert_eq!(
            service.register(location(base, "watched"), mask, 10),
            Ok(id)
        );
        assert_eq!(service.shared.state.lock_unpoisoned().deadlines.len(), 1);
        assert_eq!(service.action(0, op::POLL), 0);
        let file = dir.join("猫");
        fs::write(&file, "abc").unwrap();
        wait_key(&mut service, id);
        let event = service.next(id).unwrap();
        assert_eq!(
            (event.kind, event.name.as_deref()),
            (op::CREATE, Some("猫"))
        );
        assert!(service.next(id).is_none());
        assert_eq!(service.action(id, op::RESET), 1);
        fs::File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(std::time::UNIX_EPOCH + Duration::from_secs(3600))
            .unwrap();
        wait_key(&mut service, id);
        assert_eq!(service.next(id).unwrap().kind, op::MODIFY);
        assert!(service.next(id).is_none());
        fs::remove_file(file).unwrap();
        assert_eq!(service.action(id, op::RESET), 1);
        wait_key(&mut service, id);
        assert_eq!(service.next(id).unwrap().kind, op::DELETE);
        assert!(service.next(id).is_none());
        assert_eq!(service.action(id, op::RESET), 1);
        fs::rename(&dir, base.join("old")).unwrap();
        fs::create_dir(&dir).unwrap();
        wait_key(&mut service, id);
        assert_eq!(service.action(id, op::VALID), 0);
        assert!(service.next(id).is_none());
        let second = service
            .register(location(base, "watched"), mask, 10)
            .unwrap();
        assert_ne!(second, id);
        service.action(second, op::CANCEL);
        assert_eq!(service.action(second, op::VALID), 0);
        {
            let state = service.shared.state.lock_unpoisoned();
            assert!(state.deadlines.is_empty());
            assert!(state.queues.keys.is_empty());
        }
        service.action(0, op::CLOSE);
        assert_eq!(service.action(0, op::POLL), op::CLOSED);
        assert_eq!(service.action(0, op::CHECK_OPEN), op::CLOSED);
        assert_eq!(
            service.action(op::BEFORE_MODIFIERS, op::CHECK_OPEN),
            if cfg!(windows) { op::CLOSED } else { 0 }
        );
        service.worker.take().unwrap().join().unwrap();
    }

    #[test]
    fn polling_reregistration_keeps_pending_changes() {
        let root = tempfile::tempdir().unwrap();
        let base = root.path();
        let sub = base.join("sub");
        fs::create_dir(&sub).unwrap();
        for index in 0..512 {
            fs::write(sub.join(index.to_string()), "").unwrap();
        }
        let loc = location(base, ".");
        let mut service = Service::new().unwrap();
        service.interval = Duration::from_secs(60);
        let mask = op::CREATE | op::FILE_TREE;
        let id = service.register(loc.clone(), mask, 10).unwrap();
        fs::write(sub.join("pending"), "").unwrap();
        let start = Instant::now();
        for _ in 0..8 {
            assert_eq!(service.register(loc.clone(), mask, 10), Ok(id));
        }
        let renew = start.elapsed();
        let start = Instant::now();
        for _ in 0..8 {
            assert_eq!(snapshot(loc.clone(), true).unwrap().1.len(), 514);
        }
        eprintln!(
            "8 renewals {renew:?}, 8 full listings {:?}",
            start.elapsed()
        );
        let scan = snapshot(loc.clone(), true);
        service.shared.state.lock_unpoisoned().update(id, scan);
        assert_eq!(service.action(0, op::POLL), id);
        assert_eq!(service.register(loc, mask | op::DELETE, 10), Ok(id));
        let event = service.next(id).unwrap();
        assert_eq!(
            (event.kind, event.name.as_deref()),
            (op::CREATE, Some("sub/pending"))
        );
        assert!(service.next(id).is_none());
        service.action(0, op::CLOSE);
        service.worker.take().unwrap().join().unwrap();
    }

    #[test]
    fn polling_tree_reregistration() {
        let root = tempfile::tempdir().unwrap();
        let base = root.path();
        fs::create_dir_all(base.join("a/b")).unwrap();
        fs::write(base.join("a/b/old"), "").unwrap();
        #[cfg(unix)]
        symlink("../..", base.join("a/b/loop")).unwrap();
        let mut service = Service::new().unwrap();
        let loc = location(base, ".");
        let mask = op::CREATE | op::DELETE;
        let id = service.register(loc.clone(), mask, 10).unwrap();
        assert_eq!(
            service.register(loc.clone(), mask | op::FILE_TREE, 10),
            Ok(id)
        );
        fs::write(base.join("a/b/new"), "").unwrap();
        let scan = snapshot(loc.clone(), true);
        service.shared.state.lock_unpoisoned().update(id, scan);
        assert_eq!(service.action(0, op::POLL), id);
        assert_eq!(service.register(loc.clone(), mask, 10), Ok(id));
        let event = service.next(id).unwrap();
        assert_eq!(
            (event.kind, event.name.as_deref()),
            (op::CREATE, Some("a/b/new"))
        );
        assert!(service.next(id).is_none());
        assert_eq!(service.action(id, op::RESET), 1);
        fs::remove_file(base.join("a/b/new")).unwrap();
        let scan = snapshot(loc, false);
        service.shared.state.lock_unpoisoned().update(id, scan);
        assert_eq!(service.action(0, op::POLL), 0);
    }

    #[test]
    fn polling_filters_overflow_and_confinement() {
        let root = tempfile::tempdir().unwrap();
        let base = root.path().join("mount");
        fs::create_dir(&base).unwrap();
        #[cfg(unix)]
        {
            fs::create_dir(root.path().join("private")).unwrap();
            symlink("../private", base.join("outside")).unwrap();
        }
        fs::write(base.join("regular"), "x").unwrap();
        let mut service = Service::new().unwrap();
        #[cfg(unix)]
        assert!(
            service
                .register(location(&base, "outside"), op::CREATE, 2)
                .is_err()
        );
        assert_eq!(
            service.register(location(&base, "absent"), op::CREATE, 2),
            Err(path_io::MISSING)
        );
        assert_eq!(
            service.register(location(&base, "regular"), op::CREATE, 2),
            Err(path_io::NOT_DIRECTORY)
        );
        assert!(service.worker.is_none());
        let loc = location(&base, ".");
        let id = service.register(loc.clone(), op::MODIFY, 2).unwrap();
        fs::write(base.join("one"), "1").unwrap();
        service
            .shared
            .state
            .lock_unpoisoned()
            .update(id, snapshot(loc.clone(), false));
        assert_eq!(service.action(0, op::POLL), id);
        assert_eq!(service.next(id).unwrap().kind, op::MODIFY);
        assert!(service.next(id).is_none());
        assert_eq!(service.action(id, op::RESET), 1);
        for name in ["two", "three", "four"] {
            fs::write(base.join(name), name).unwrap();
        }
        service
            .shared
            .state
            .lock_unpoisoned()
            .update(id, snapshot(loc, false));
        assert_eq!(service.action(0, op::POLL), id);
        service.action(0, op::CLOSE);
        let event = service.next(id).unwrap();
        assert_eq!((event.kind, event.name), (op::OVERFLOW, None));
        assert!(service.next(id).is_none());
    }
}
