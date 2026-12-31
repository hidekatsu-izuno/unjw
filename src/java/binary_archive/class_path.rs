use std::{
    cell::OnceCell,
    collections::{BTreeMap, HashMap, HashSet},
    fs,
    io::{Cursor, Read, Seek},
    path::{self, Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

use anyhow::{Context, Result, anyhow, ensure};
use url::Url;

use super::{
    BinaryArchive, Bytes, Dependency, Entry, JavaVersion, Kind, Library, Manifest, Scope, Unit,
    UnitIndex,
};

impl<R: Read + Seek> BinaryArchive<R> {
    /// Append resolved libraries without rewriting the application manifest.
    pub fn append_class_path(&mut self, paths: &[PathBuf], target: JavaVersion) -> Result<()> {
        let mut archives = Archives::new(self.jar_view);
        let mut entries = Vec::new();
        // The project JAR may already reference copies of the same Maven
        // artifacts in lib/. Avoid registering their resources a second time.
        let mut seen: HashSet<Bytes> = (0..self.units.len())
            .filter_map(|unit| self.dependency_bytes(unit)).collect();
        for path in paths {
            let path = fs::canonicalize(path)?;
            let library = archives.library(&path)?
                .with_context(|| format!("missing library {}", path.display()))?;
            if !seen.insert(library.archive.clone().into_inner().into_inner()) {
                continue;
            }
            let (mut unit, dependency) = library.into_unit(target)
                .with_context(|| format!("indexing {}", path.display()))?;
            unit.scope = Scope::Dependency;
            unit.path = path.to_string_lossy().into_owned();
            entries.push((unit, dependency));
        }
        self.append_manifest_entries(entries);
        Ok(())
    }

    /// Snapshot explicitly configured Java 8 extension directories at link time.
    /// Never search the build host's own JDK or consult ambient environment variables.
    pub fn install_extensions(&mut self, dirs: &str) -> Result<()> {
        ensure!(self.release == 8, "java.ext.dirs requires --java-version 8");
        let mut archives = Archives::new(self.jar_view);
        let mut seen = HashSet::new();
        let mut entries = Vec::new();
        for directory in std::env::split_paths(dirs).filter(|path| !path.as_os_str().is_empty()) {
            let files = match fs::read_dir(&directory) {
                Ok(files) => files,
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                    ) =>
                {
                    continue;
                }
                Err(e) => {
                    return Err(e).with_context(|| format!("reading {}", directory.display()));
                }
            };
            // Preserve explicit directory precedence and make builds reproducible.
            let mut paths = files
                .map(|file| file.map(|entry| entry.path()))
                .collect::<std::io::Result<Vec<_>>>()?;
            paths.sort();
            for path in paths {
                if path.file_name().is_some_and(|name| name == "meta-index") || !path.is_file() {
                    continue;
                }
                let path = fs::canonicalize(path)?;
                if !seen.insert(path.clone()) {
                    continue;
                }
                if let Some(jar) = archives.library(&path)? {
                    let (mut unit, dependency) = jar
                        .into_unit(JavaVersion::Java8)
                        .with_context(|| format!("indexing extension {}", path.display()))?;
                    unit.scope = Scope::Extension;
                    unit.path = path.to_string_lossy().into_owned();
                    entries.push((unit, dependency));
                }
            }
        }
        self.append_manifest_entries(entries);
        Ok(())
    }

    /// Add local JARs and directories from the manifest in application loader order.
    pub fn resolve_manifest_class_path(
        &mut self,
        application: &Path,
        target: JavaVersion,
    ) -> Result<()> {
        let mut archives = Archives::new(self.jar_view);
        self.resolve_boot_path(target, &mut archives)?;
        if self.manifest_class_path.is_empty() {
            return Ok(());
        }
        // The JVM starts Boot's launcher from the outer archive. Manifest
        // dependencies belong to its system loader, ahead of the nested path.
        let scope = match self.kind {
            Kind::SpringBootJar | Kind::SpringBootWar => Scope::Launcher,
            Kind::Jar => Scope::Dependency,
            Kind::War => return Ok(()),
        };
        ensure!(
            self.named_modules.is_empty()
                && !self
                    .units
                    .iter()
                    .any(|unit| unit.scope == scope && unit.library.is_some()),
            "the archive's class or module path is already resolved"
        );
        let entries =
            archives.manifest_entries(application, target, &self.units[0].manifest, scope)?;
        self.manifest_links = archives.manifest_links;
        self.append_manifest_entries(entries);
        Ok(())
    }

    pub(super) fn append_manifest_entries(&mut self, entries: Vec<(Unit, Dependency)>) {
        for (mut unit, dependency) in entries {
            // Library i is always unit i + 1. Keep the outer launcher last.
            unit.library = Some(self.dependencies.len());
            self.units.insert(self.dependencies.len() + 1, unit);
            self.dependencies.push(dependency);
        }
    }
}

impl Archives {
    pub(super) fn manifest_entries(
        &mut self,
        application: &Path,
        target: JavaVersion,
        manifest: &Manifest,
        scope: Scope,
    ) -> Result<Vec<(Unit, Dependency)>> {
        let mut entries = Vec::new();
        // The system loader canonicalizes the launch path before converting
        // it to a URL. Manifest dependencies keep their own URL as the base,
        // even if a dependency is itself a symbolic link. In-memory callers
        // can supply a nominal application path that does not exist on disk.
        let application = fs::canonicalize(application)
            .or_else(|_| path::absolute(application))
            .context("resolving the application JAR path")?;
        let root_directory = application
            .parent()
            .context("expected an application JAR file")?;
        let root = Url::from_file_path(&application)
            .map_err(|()| anyhow!("cannot represent {} as a file URL", application.display()))?;
        let root = LoaderUrl::new(root);
        let mut pending = Vec::new();
        extend(&mut pending, &root, manifest, target)
            .with_context(|| format!("invalid manifest Class-Path in {}", application.display()))?;
        let mut origins = HashMap::from([(root.clone(), String::from("."))]);
        let mut seen = HashSet::from([root.clone()]);
        let mut deployment_names = HashSet::from([String::from(".")]);
        let mut alias = 0usize;
        let mut links = vec![(root, pending.clone())];
        while let Some(mut url) = pending.pop() {
            let jar_fragment = take_jar_fragment(&mut url);
            if !seen.insert(url.clone()) || (jar_fragment && target.release() < 17) {
                continue;
            }
            let Some((path, directory)) = local_path(&url) else {
                continue;
            };
            let mut origin = path
                .strip_prefix(root_directory)
                .unwrap_or(&path)
                .to_string_lossy()
                .into_owned();
            let Some((mut unit, dependency)) = self.open_local(path, directory, target, None)
            else {
                continue;
            };
            if directory {
                if origin.is_empty() {
                    origin.push('.');
                }
                if !origin.ends_with('/') {
                    origin.push('/');
                }
            }
            // A JAR's dependencies precede the next sibling in the manifest.
            let start = pending.len();
            if extend(&mut pending, &url, &unit.manifest, target).is_err() {
                continue;
            }
            // Different URL spellings can decode to the same file. Keep
            // sharing its snapshot but give each loader a distinct address
            // for URL equality and for the child loader's manifest graph.
            if !deployment_names.insert(origin.clone()) {
                let leaf = origin.trim_end_matches('/').rsplit('/').next().unwrap();
                let suffix = if directory { "/" } else { "" };
                loop {
                    alias += 1;
                    let candidate = format!("@alias/{alias}/{leaf}{suffix}");
                    if deployment_names.insert(candidate.clone()) {
                        origin = candidate;
                        break;
                    }
                }
            }
            origins.insert(url.clone(), origin.clone());
            if start != pending.len() {
                links.push((url, pending[start..].to_vec()));
            }
            unit.malformed_jar_url = jar_fragment;
            unit.path = origin;
            unit.scope = scope;
            entries.push((unit, dependency));
        }
        // Keep cross edges and cycles. A child URLClassLoader may start at
        // any one of these JARs, in a different order than the system loader.
        for (source, children) in links {
            let targets: Vec<_> = children
                .into_iter()
                .rev()
                .filter_map(|mut url| {
                    if take_jar_fragment(&mut url) && target.release() < 17 {
                        return None;
                    }
                    origins.get(&url).cloned()
                })
                .collect();
            if !targets.is_empty() {
                self.manifest_links
                    .insert(origins[&source].clone(), targets);
            }
        }
        Ok(entries)
    }
}

// Archives lives only during class-path expansion. The ZIP cursor is
// independent for each consumer. Prefix views use the physical archive
// directly and never populate the whole-JAR index.
#[derive(Clone)]
pub(super) struct CachedLibrary {
    modified: i64,
    view: super::JarView,
    pub(super) archive: Library,
    index: Rc<[OnceCell<(u16, Arc<UnitIndex>)>; 2]>,
}

impl CachedLibrary {
    pub(super) fn into_unit(self, target: JavaVersion) -> Result<(Unit, Dependency)> {
        self.into_loader_unit(target, false)
    }

    pub(super) fn into_loader_unit(
        mut self,
        target: JavaVersion,
        boot_nested: bool,
    ) -> Result<(Unit, Dependency)> {
        let cache = &self.index[usize::from(boot_nested)];
        let index = match cache.get() {
            Some((release, index)) if *release == target.release() => Arc::clone(index),
            _ => {
                let mut index = UnitIndex::jar(&mut self.archive, target, self.view, boot_nested)?;
                if boot_nested && self.archive.has_duplicate_names() {
                    Arc::get_mut(&mut index)
                        .expect("new unit index")
                        .boot_members = super::boot_members::overrides(&self.archive)?.into();
                }
                let _ = cache.set((target.release(), Arc::clone(&index)));
                index
            }
        };
        Ok((
            Unit {
                path: String::new(),
                scope: Scope::Dependency,
                index,
                library: None,
                malformed_jar_url: false,
                archive_modified: self.modified,
            },
            Dependency::Jar(self.archive),
        ))
    }
}

// The parent and child loaders have separate URL order and class identity,
// but a physical file needs just one snapshot during deployment analysis.
#[derive(Default)]
pub(super) struct Archives {
    view: super::JarView,
    pub(super) manifest_links: BTreeMap<String, Vec<String>>,
    paths: HashMap<PathBuf, CachedLibrary>,
    // Sorted by content within each length. Bytes shares the cursor's
    // allocation, so this index does not keep a second copy of a JAR.
    contents: HashMap<u64, Vec<(Bytes, CachedLibrary)>>,
}

enum Snapshot {
    Shared(CachedLibrary),
    Fresh(Bytes),
}

impl Archives {
    pub(super) fn new(view: super::JarView) -> Self {
        Self {
            view,
            ..Self::default()
        }
    }

    pub(super) fn library(&mut self, path: &Path) -> Result<Option<CachedLibrary>> {
        if !path.is_file() {
            return Ok(None);
        }
        let key = fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
        if let Some(archive) = self.paths.get(&key) {
            return Ok(Some(archive.clone()));
        }
        let mut file =
            fs::File::open(path).with_context(|| format!("opening {}", path.display()))?;
        let size = file.metadata()?.len();
        let snapshot = self
            .read_snapshot(&mut file, size)
            .with_context(|| format!("reading {}", path.display()))?;
        // A filesystem read failure is an error. An unreadable ZIP, including
        // a truncated central directory, is skipped by the class loader.
        let Ok(mut archive) = self.open_snapshot(snapshot) else {
            return Ok(None);
        };
        archive.modified = file.metadata()?.modified().map(super::modified_millis).unwrap_or(0);
        self.paths.insert(key, archive.clone());
        Ok(Some(archive))
    }

    pub(super) fn open_bytes(&mut self, data: Bytes) -> zip::result::ZipResult<CachedLibrary> {
        let bucket = self.contents.entry(data.len() as u64).or_default();
        match bucket.binary_search_by(|(bytes, _)| bytes.cmp(&data)) {
            Ok(i) => Ok(bucket[i].1.clone()),
            Err(i) => {
                let library = CachedLibrary {
                    modified: 0,
                    view: self.view,
                    archive: Library::new(Cursor::new(data.clone()))?,
                    index: Default::default(),
                };
                bucket.insert(i, (data, library.clone()));
                Ok(library)
            }
        }
    }

    pub(super) fn open_reader(
        &mut self,
        reader: &mut impl Read,
        size: u64,
    ) -> zip::result::ZipResult<CachedLibrary> {
        let snapshot = self.read_snapshot(reader, size)?;
        self.open_snapshot(snapshot)
    }

    fn open_snapshot(&mut self, snapshot: Snapshot) -> zip::result::ZipResult<CachedLibrary> {
        match snapshot {
            Snapshot::Shared(library) => Ok(library),
            Snapshot::Fresh(data) => self.open_bytes(data),
        }
    }

    // Compare through EOF, including the ZIP reader's final integrity check.
    // The candidates share the prefix already read, so their next chunks are
    // sorted as well. A mismatch needs just one copy of the shared prefix.
    fn read_snapshot(&self, reader: &mut impl Read, size: u64) -> std::io::Result<Snapshot> {
        let mut bytes = Vec::new();
        if let Some(mut candidates) = self
            .contents
            .get(&size)
            .map(Vec::as_slice)
            .filter(|b| !b.is_empty())
        {
            let mut offset = 0;
            let mut buffer = [0; 16384];
            loop {
                let n = match reader.read(&mut buffer) {
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                    result => result?,
                };
                let (first, archive) = &candidates[0];
                if n == 0 && offset == first.len() {
                    return Ok(Snapshot::Shared(archive.clone()));
                }
                let chunk = &buffer[..n];
                if n != 0 && n <= first.len() - offset {
                    let end = offset + n;
                    if candidates.len() == 1 && &first[offset..end] == chunk {
                        offset = end;
                        continue;
                    }
                    let start = candidates.partition_point(|(data, _)| &data[offset..end] < chunk);
                    let rest = &candidates[start..];
                    let equal = rest.partition_point(|(data, _)| &data[offset..end] == chunk);
                    if equal != 0 {
                        candidates = &rest[..equal];
                        offset = end;
                        continue;
                    }
                }
                // The file may have changed length since metadata was read.
                bytes.reserve_exact(first.len());
                bytes.extend_from_slice(&first[..offset]);
                bytes.extend_from_slice(chunk);
                break;
            }
        } else {
            // Bound the initial allocation even for a forged member size.
            bytes.reserve_exact(size.min(32 * 1024 * 1024) as usize);
        }
        reader.read_to_end(&mut bytes)?;
        Ok(Snapshot::Fresh(Bytes::from(bytes)))
    }

    // Both the system and Boot child loaders ignore missing or unusable URLs.
    // Reuse a directory scan when Boot already enumerated its nested libraries.
    pub(super) fn open_local(
        &mut self,
        path: PathBuf,
        directory: bool,
        target: JavaVersion,
        scanned: Option<(Vec<Entry>, Directory)>,
    ) -> Option<(Unit, Dependency)> {
        if directory {
            if !path.is_dir() {
                return None;
            }
            let (entries, directory) = scanned.unwrap_or_else(|| index_directory(path));
            return Some((
                Unit {
                    path: String::new(),
                    scope: Scope::Dependency,
                    index: Arc::new(UnitIndex {
                        boot_members: Default::default(),
                        entries,
                        version_resources: Vec::new(),
                        manifest: Arc::default(),
                    }),
                    library: None,
                    malformed_jar_url: false,
                    archive_modified: 0,
                },
                Dependency::Directory(directory),
            ));
        }
        self.library(&path).ok()??.into_unit(target).ok()
    }
}

pub(super) fn entries(manifest: &Manifest) -> impl DoubleEndedIterator<Item = &str> {
    manifest
        .get("Class-Path")
        .unwrap_or_default()
        .split_ascii_whitespace()
}

// URLClassPath constructs every URL before publishing the referring
// loader. A malformed URL invalidates that loader and all its outgoing
// links. A well-formed remote URL is simply outside the local search path.
pub(super) fn extend(
    pending: &mut Vec<LoaderUrl>,
    base: &LoaderUrl,
    manifest: &Manifest,
    target: JavaVersion,
) -> Result<()> {
    let start = pending.len();
    for entry in entries(manifest).rev() {
        match resolve_entry(base, entry, target.release()) {
            Ok(Some(url)) => pending.push(url),
            Ok(None) => {}
            Err(error) => {
                pending.truncate(start);
                return Err(error).with_context(|| format!("invalid Class-Path URL {entry:?}"));
            }
        }
    }
    Ok(())
}

// URLClassPath deduplicates by URL spelling, before FileURLMapper decodes
// the filename. In particular a literal non-ASCII character and its UTF-8
// escapes are distinct, as are an empty authority and explicit localhost.
#[derive(Clone, Eq, PartialEq, Hash)]
pub(super) struct LoaderUrl {
    url: Url,
    localhost: bool,
    // URLStreamHandler normalizes dot segments only on relative joins.
    // Keep absolute spellings for loader identity and filesystem traversal.
    #[cfg(unix)]
    literal_path: Option<Box<str>>,
}

impl LoaderUrl {
    pub(super) fn new(url: Url) -> Self {
        #[cfg(unix)]
        let url = {
            let mut url = url;
            // A launch path already comes from Url::from_file_path. Protect
            // its escapes just like those in subsequent manifest references.
            if url.path().contains('%') {
                url.set_path(&url.path().replace('%', "%25"));
            }
            url
        };
        Self {
            url,
            localhost: false,
            #[cfg(unix)]
            literal_path: None,
        }
    }

    pub(super) fn has_query(&self) -> bool {
        self.url.query().is_some()
    }

    pub(super) fn join(&self, entry: &str) -> Result<Self> {
        let spec = if entry.get(..5).is_some_and(|s| s.eq_ignore_ascii_case("file:")) {
            &entry[5..]
        } else {
            entry
        };
        let authority = spec.strip_prefix("//");
        let localhost = authority.map_or(self.localhost, |s| {
            s.split(['/', '?', '#'])
                .next()
                .is_some_and(|host| host.eq_ignore_ascii_case("localhost"))
        });
        // A query without a filename replaces the last path component in
        // java.net.URL. FileURLMapper then includes '?' in the filename.
        let query_only = spec.starts_with('?');
        #[cfg(unix)]
        let literal_path = {
            let raw = spec.split(['?', '#']).next().unwrap_or_default();
            if raw.is_empty() {
                if query_only {
                    self.literal_path.as_deref().and_then(|p| {
                        let dir = &p[..=p.rfind('/')?];
                        has_dot_segment(dir).then(|| dir.into())
                    })
                } else {
                    self.literal_path.clone()
                }
            } else {
                let path = raw
                    .strip_prefix("//")
                    .and_then(|s| s.find('/').map(|i| &s[i..]))
                    .unwrap_or(raw);
                (path.starts_with('/') && has_dot_segment(path)).then(|| path.into())
            }
        };
        let entry = if query_only { spec } else { entry };
        // Keep escaped dot segments opaque through URL resolution. A Unix
        // backslash is a filename byte, not a directory separator.
        #[cfg(unix)]
        let entry = if entry.contains(['%', '\\']) {
            std::borrow::Cow::Owned(entry.replace('%', "%25").replace('\\', "%5C"))
        } else {
            std::borrow::Cow::Borrowed(entry)
        };
        Ok(Self {
            url: if query_only {
                self.url.join("./")?.join(entry.as_ref())?
            } else {
                self.url.join(entry.as_ref())?
            },
            localhost,
            #[cfg(unix)]
            literal_path,
        })
    }
}

fn resolve_entry(base: &LoaderUrl, entry: &str, release: u16) -> Result<Option<LoaderUrl>> {
    // java.net.URL accepts a single optional URL: prefix.
    let entry = if entry
        .get(..4)
        .is_some_and(|s| s.eq_ignore_ascii_case("url:"))
    {
        &entry[4..]
    } else {
        entry
    };
    let resolved = base.join(entry)?;
    let url = &resolved.url;
    match url.scheme() {
        "file" if !url.has_host() => return Ok(Some(resolved)),
        "file" | "ftp" | "http" | "https" => {}
        "jrt" | "jmod" if release >= 9 => {}
        "mailto" => ensure!(!url.path().is_empty(), "missing mail address"),
        "jar" => {
            let location = &url[url::Position::BeforePath..url::Position::AfterQuery];
            let (archive, _) = location
                .rsplit_once("!/")
                .context("missing !/ in jar URL")?;
            let inner = Url::parse(archive)?;
            ensure!(
                matches!(inner.scheme(), "file" | "ftp" | "http" | "https" | "mailto")
                    || release >= 9 && matches!(inner.scheme(), "jrt" | "jmod"),
                "invalid archive URL protocol"
            );
        }
        protocol => anyhow::bail!("unknown protocol: {protocol}"),
    }
    Ok(None)
}

#[cfg(unix)]
fn has_dot_segment(path: &str) -> bool {
    path.split('/').any(|part| matches!(part, "." | ".."))
}

fn is_directory(loader: &LoaderUrl) -> bool {
    let path = loader.url.path();
    #[cfg(unix)]
    let path = loader.literal_path.as_deref().unwrap_or(path);
    loader.url.query().unwrap_or(path).ends_with('/')
}

fn decode_escapes(value: &[u8]) -> Option<Vec<u8>> {
    let mut bytes = value.iter().copied();
    let mut result = Vec::with_capacity(value.len());
    while let Some(byte) = bytes.next() {
        result.push(if byte == b'%' {
            let high = char::from(bytes.next()?).to_digit(16)?;
            let low = char::from(bytes.next()?).to_digit(16)?;
            (high * 16 + low) as u8
        } else {
            byte
        });
    }
    Some(result)
}

// URLClassPath and FileURLMapper use URL.getFile(), which includes '?' and
// the query. Keep the original URL for deduplication and relative references.
pub(super) fn local_path(loader: &LoaderUrl) -> Option<(PathBuf, bool)> {
    let url = &loader.url;
    let mut path = url.to_file_path().ok()?;
    #[cfg(unix)]
    {
        use std::os::unix::ffi::{OsStrExt, OsStringExt};
        let bytes = loader.literal_path.as_deref().map_or_else(
            || path.as_os_str().as_bytes(),
            str::as_bytes,
        );
        if loader.literal_path.is_some() || bytes.contains(&b'%') {
            path = std::ffi::OsString::from_vec(decode_escapes(bytes)?).into();
        }
    }
    if let Some(query) = url.query() {
        let suffix = decode_escapes(query.as_bytes())?;
        #[cfg(unix)]
        let suffix = decode_escapes(&suffix)?;
        path.as_mut_os_string().push("?");
        path.as_mut_os_string().push(String::from_utf8(suffix).ok()?);
    }
    Some((path, is_directory(loader)))
}

// Loader identity ignores fragments, including when the first lookup
// failed on Java 8/11. A directory does not construct a jar: URL.
pub(super) fn take_jar_fragment(loader: &mut LoaderUrl) -> bool {
    let jar_fragment = loader.url.fragment().is_some() && !is_directory(loader);
    loader.url.set_fragment(None);
    jar_fragment
}

pub(super) struct Directory {
    root: PathBuf,
    // Keep the logical class path name even when its target has a different
    // name. Do not resolve an alias again when embedding the resource.
    aliases: HashMap<String, PathBuf>,
    // Directory resources follow the regular file indices. They are not
    // physical files and must not enter the class or module index.
    pub listings: Vec<Listing>,
}

impl Directory {
    pub(super) fn member(&self, name: &str) -> PathBuf {
        self.aliases
            .get(name)
            .cloned()
            .unwrap_or_else(|| self.root.join(name))
    }
}

pub(super) struct Listing {
    pub path: String,
    pub(super) children: Vec<String>,
}

impl Listing {
    pub fn encoded_names(&self) -> Vec<u8> {
        // File names may contain newlines. Use NUL until the stream opens
        // and the runtime knows which locale to use for sorting.
        let mut bytes = Vec::new();
        for name in &self.children {
            bytes.extend_from_slice(name.as_bytes());
            bytes.push(0);
        }
        bytes
    }
}

pub(super) fn index_directory(root: PathBuf) -> (Vec<Entry>, Directory) {
    let mut listings = Vec::new();
    let canonical = fs::canonicalize(&root).ok();
    let root = canonical.clone().unwrap_or(root);
    // Track only the active branch. A sibling alias to a directory already
    // scanned under another name contributes a separate resource tree.
    let mut active = HashSet::new();
    let mut aliases = HashMap::new();
    let mut pending = vec![(root.clone(), Some(String::new()))];
    let mut names = Vec::new();
    while let Some((directory, prefix)) = pending.pop() {
        let Some(prefix) = prefix else {
            active.remove(&directory);
            continue;
        };
        let Ok(children) = fs::read_dir(&directory) else {
            continue;
        };
        active.insert(directory.clone());
        pending.push((directory, None));
        let mut listing = Vec::new();
        for child in children.flatten() {
            let file_name = child.file_name();
            let Some(file_name) = file_name.to_str() else {
                continue;
            };
            let name = if prefix.is_empty() {
                file_name.to_owned()
            } else {
                format!("{prefix}/{file_name}")
            };
            // Directory streams list names even for dangling links.
            listing.push(file_name.to_owned());
            let Ok(mut kind) = child.file_type() else {
                continue;
            };
            let mut path = child.path();
            if kind.is_symlink() {
                let Some(base) = canonical.as_ref() else {
                    continue;
                };
                let Ok(target) = fs::canonicalize(&path) else {
                    continue;
                };
                if !target.starts_with(base) {
                    continue;
                }
                let Ok(metadata) = fs::symlink_metadata(&target) else {
                    continue;
                };
                kind = metadata.file_type();
                path = target;
            }
            if kind.is_dir() && !active.contains(&path) {
                pending.push((path, Some(name)));
            } else if kind.is_file() {
                if path != root.join(&name) {
                    aliases.insert(name.clone(), path);
                }
                names.push(name);
            }
        }
        listing.sort_unstable();
        listings.push(Listing {
            path: if prefix.is_empty() {
                prefix
            } else {
                format!("{prefix}/")
            },
            children: listing,
        });
    }
    listings.sort_unstable_by(|a, b| a.path.cmp(&b.path));
    names.sort_unstable();
    let files = names
        .into_iter()
        .enumerate()
        .map(|(index, name)| Entry {
            archive_name: name.clone(),
            name,
            release: None,
            index,
        })
        .collect();
    (
        files,
        Directory {
            root,
            aliases,
            listings,
        },
    )
}
