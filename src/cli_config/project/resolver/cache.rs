//! Share Central's standard local layout with Maven. Other HTTPS repositories
//! have no Maven repository ID in the project config, so keep them isolated.
use super::*;
use std::{env, io::ErrorKind};

pub(super) const CENTRAL: &str = "https://repo.maven.apache.org/maven2";

fn central(source: &str) -> bool {
    matches!(source, CENTRAL | "https://repo1.maven.org/maven2")
}

fn maven_repository() -> Result<PathBuf> {
    if let Some(path) = env::var_os("MAVEN_REPO_LOCAL").filter(|v| !v.is_empty()) {
        return Ok(std::path::absolute(path)?);
    }
    let home = env::home_dir().context("missing home directory for Maven repository")?;
    let m2 = home.join(".m2");
    let settings = m2.join("settings.xml");
    let xml = match fs::read_to_string(&settings) {
        Ok(xml) => xml,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(m2.join("repository")),
        Err(e) => return Err(e).with_context(|| settings.display().to_string()),
    };
    ensure!(
        !xml.contains("<!DOCTYPE"),
        "DTD forbidden in Maven settings"
    );
    let doc = fastxml::Parser::from_reader(xml.as_bytes())
        .parse()
        .map_err(|_| anyhow::anyhow!("invalid XML in {}", settings.display()))?;
    let root = doc.get_root_element_ro()?;
    let Some(path) = pom::text(&root, "localRepository").filter(|p| !p.is_empty()) else {
        return Ok(m2.join("repository"));
    };
    let mut expanded = String::new();
    let mut rest = path.as_str();
    while let Some((prefix, tail)) = rest.split_once("${") {
        expanded.push_str(prefix);
        let (key, suffix) = tail
            .split_once('}')
            .context("unfinished localRepository property")?;
        if key == "user.home" {
            expanded.push_str(home.to_str().context("non-UTF-8 home directory")?);
        } else if let Some(name) = key.strip_prefix("env.") {
            expanded.push_str(&env::var(name).context("missing localRepository variable")?);
        } else {
            bail!("unsupported localRepository property, set MAVEN_REPO_LOCAL");
        }
        rest = suffix;
    }
    expanded.push_str(rest);
    let path = PathBuf::from(expanded);
    ensure!(path.is_absolute(), "Maven localRepository must be absolute");
    Ok(path)
}

fn private_path(source: &str, path: &str) -> Option<PathBuf> {
    let cache = env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::home_dir().map(|p| p.join(".cache")))?;
    Some(
        cache
            .join("unjw/maven")
            .join(digest(source.as_bytes()).ok()?)
            .join(path),
    )
}

impl Resolver {
    pub(super) fn local_path(&self, source: &str, path: &str) -> Result<PathBuf> {
        if !source.starts_with("https://") {
            return Ok(self.root.join(source).join(path));
        }
        if !central(source) {
            return private_path(source, path).context("missing cache directory");
        }
        // Avoid reading user settings for projects without Central dependencies.
        let repository = match self.maven.get() {
            Some(dir) => dir,
            None => {
                let dir = maven_repository()?;
                self.maven.get_or_init(|| dir)
            }
        };
        let mut file = repository.join(path);
        if path.ends_with("/maven-metadata.xml") {
            file.set_file_name("maven-metadata-central.xml");
        }
        // Offline builds may have only the old, read-only unjw cache.
        if self.offline
            && !file.try_exists()?
            && let Some(old) = private_path(source, path)
            && old.is_file()
        {
            return Ok(old);
        }
        Ok(file)
    }
}

pub(super) fn download(source: &str, path: &str) -> Result<Option<Vec<u8>>> {
    // Import previously downloaded artifacts on demand through the same
    // checksum and publication steps as a fresh download.
    if central(source)
        && let Some(old) = private_path(source, path)
    {
        match fs::read(old) {
            Ok(bytes) => return Ok(Some(bytes)),
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
    }
    let location = format!("{source}/{path}");
    crate::runtime_cli::project::fetch(&location).with_context(|| location)
}

pub(super) fn publish(file: &Path, bytes: Vec<u8>) -> Result<Vec<u8>> {
    let dir = file.parent().unwrap();
    fs::create_dir_all(dir)?;
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    temp.write_all(&bytes)?;
    // If Maven or another process won the race, verify the file we will use.
    match temp.persist_noclobber(file) {
        Ok(_) => Ok(bytes),
        Err(e) if e.error.kind() == ErrorKind::AlreadyExists => Ok(fs::read(file)?),
        Err(e) => Err(e.into()),
    }
}
