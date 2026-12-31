//! Resolve mutable Maven metadata only when the lock has no matching pin.
//! The lock tracks immutable artifact checksums, not the current metadata.
use super::*;
use fastxml::{Parser, XmlRoNode};
use pom::{child, text};
use version::Range;

impl Resolver {
    fn metadata(&mut self, path: &str) -> Result<Vec<XmlRoNode>> {
        if let Some(saved) = self.metadata.get(path) {
            return Ok(saved.clone());
        }
        let mut result = vec![];
        for source in &self.repositories {
            let remote = source.starts_with("https://");
            let file = self.local_path(source, path)?;
            let bytes = if remote && !self.offline {
                let Some(bytes) = crate::runtime_cli::project::fetch(&format!("{source}/{path}"))?
                else {
                    continue;
                };
                bytes
            } else {
                match fs::read(&file) {
                    Ok(bytes) => bytes,
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                    Err(e) => return Err(e.into()),
                }
            };
            let xml = std::str::from_utf8(&bytes)?;
            ensure!(!xml.contains("<!DOCTYPE"), "DTD forbidden in {path}");
            let doc = Parser::from_reader(bytes.as_slice()).parse()?;
            let root = doc.get_root_element_ro()?;
            ensure!(
                root.get_name() == "metadata",
                "invalid Maven metadata at {path}"
            );
            result
                .push(child(&root, "versioning").context("missing versioning in Maven metadata")?);
            if remote && !self.offline {
                let dir = file.parent().unwrap();
                fs::create_dir_all(dir)?;
                let mut pending = tempfile::NamedTempFile::new_in(dir)?;
                pending.write_all(&bytes)?;
                pending.persist(file)?;
            }
        }
        self.metadata.insert(path.to_owned(), result.clone());
        Ok(result)
    }

    pub(super) fn release(&mut self, key: &str) -> Result<Option<String>> {
        self.release_for(key, None)
    }

    pub(super) fn release_for(
        &mut self,
        key: &str,
        current: Option<&str>,
    ) -> Result<Option<String>> {
        fn major(version: &str) -> &str {
            version.split(['.', '-', '_']).next().unwrap_or(version)
        }
        let (group, name) = key.split_once(':').context("expected groupId:artifactId")?;
        let path = format!("{}/{name}/maven-metadata.xml", group.replace('.', "/"));
        let versions = self.metadata(&path)?;
        let valid = |v: &String| {
            component(v)
                && !matches!(v.as_str(), "latest" | "exclude")
                && !v.ends_with("-SNAPSHOT")
                && current.is_none_or(|old| major(v) == major(old))
        };
        let releases = versions
            .iter()
            .filter_map(|v| text(v, "release"))
            .filter(valid);
        Ok(releases.max_by(|a, b| version::compare(a, b)).or_else(|| {
            versions
                .iter()
                .filter_map(|v| child(v, "versions"))
                .flat_map(|v| v.get_child_elements())
                .filter(|el| el.get_name() == "version")
                .filter_map(|el| el.get_content())
                .map(|v| v.trim().to_owned())
                .filter(valid)
                .max_by(|a, b| version::compare(a, b))
        }))
    }

    fn pin(&self, key: &str) -> Result<Option<String>> {
        let value = self.previous.versions.get(key);
        ensure!(
            value.is_some() || !self.locked,
            "missing locked Maven version for {key}"
        );
        Ok(value.cloned())
    }

    pub(super) fn version(&mut self, key: &str, spec: &str) -> Result<String> {
        ensure!(coordinate(key), "invalid dependency {key}");
        if spec == "latest" {
            let pin = format!("{key}:latest");
            let selected = match self.pin(&pin)? {
                Some(version) => version,
                None => self
                    .release(key)?
                    .with_context(|| format!("no release metadata for {key}"))?,
            };
            ensure!(
                component(&selected)
                    && !matches!(selected.as_str(), "latest" | "exclude")
                    && !selected.ends_with("-SNAPSHOT"),
                "invalid locked Maven version for {pin}"
            );
            self.next.versions.insert(pin, selected.clone());
            return Ok(selected);
        }
        if !spec.starts_with(['[', '(']) {
            ensure!(
                component(spec) && !matches!(spec, "LATEST" | "RELEASE"),
                "invalid Maven version {key}:{spec}"
            );
            return Ok(spec.to_owned());
        }
        self.intersection(key, &[spec.to_owned()])
    }

    pub(super) fn intersection(&mut self, key: &str, requirements: &[String]) -> Result<String> {
        ensure!(coordinate(key), "invalid Maven coordinate {key}");
        let ranges = requirements
            .iter()
            .map(|s| Range::parse(s))
            .collect::<Result<Vec<_>>>()?;
        let matches = |v: &str| component(v) && ranges.iter().all(|range| range.contains(v));
        let pin = format!("{key}:{}", requirements.join("&"));
        let selected = if let Some(v) = self.pin(&pin)? {
            v
        } else if let Some(exact) = ranges.iter().find_map(Range::exact) {
            exact.to_owned()
        } else {
            let (group, name) = key.split_once(':').unwrap();
            let path = format!("{}/{name}/maven-metadata.xml", group.replace('.', "/"));
            self.metadata(&path)?
                .iter()
                .filter_map(|v| child(v, "versions"))
                .flat_map(|v| v.get_child_elements())
                .filter(|el| el.get_name() == "version")
                .filter_map(|el| el.get_content())
                .map(|s| s.trim().to_owned())
                .filter(|v| matches(v))
                .max_by(|a, b| version::compare(a, b))
                .with_context(|| format!("no matching Maven version for {pin}"))?
        };
        ensure!(
            matches(&selected),
            "incompatible version constraints or invalid locked version for {pin}"
        );
        self.next.versions.insert(pin, selected.clone());
        Ok(selected)
    }

    pub(super) fn artifact(
        &mut self,
        key: &str,
        version: &str,
        classifier: Option<&str>,
        ext: &str,
    ) -> Result<String> {
        ensure!(
            coordinate(key)
                && component(version)
                && component(ext)
                && classifier.is_none_or(component),
            "invalid Maven coordinate {key}:{version}"
        );
        let (group, name) = key.split_once(':').unwrap();
        let base = format!("{}/{name}/{version}", group.replace('.', "/"));
        let suffix = classifier.map(|c| format!("-{c}")).unwrap_or_default();
        let Some(prefix) = version.strip_suffix("-SNAPSHOT") else {
            return Ok(format!("{base}/{name}-{version}{suffix}.{ext}"));
        };
        let pin = format!("{key}:{version}:{ext}:{}", classifier.unwrap_or(""));
        let actual = if let Some(saved) = self.pin(&pin)? {
            saved
        } else {
            let mut choices = vec![];
            for data in self.metadata(&format!("{base}/maven-metadata.xml"))? {
                if let Some(entries) = child(&data, "snapshotVersions")
                    && let Some(entry) = entries.get_child_elements().into_iter().find(|entry| {
                        text(entry, "extension").as_deref() == Some(ext)
                            && text(entry, "classifier").unwrap_or_default()
                                == classifier.unwrap_or("")
                    })
                {
                    let value = text(&entry, "value").context("missing snapshot value")?;
                    choices.push((text(&entry, "updated").unwrap_or_default(), value));
                } else if let Some(snapshot) = child(&data, "snapshot")
                    && text(&snapshot, "localCopy").as_deref() != Some("true")
                    && let (Some(timestamp), Some(build)) =
                        (text(&snapshot, "timestamp"), text(&snapshot, "buildNumber"))
                {
                    choices.push((
                        timestamp.replace('.', ""),
                        format!("{prefix}-{timestamp}-{build}"),
                    ));
                }
            }
            choices
                .into_iter()
                .max()
                .map(|(_, v)| v)
                .unwrap_or_else(|| version.to_owned())
        };
        ensure!(
            component(&actual) && actual.starts_with(&format!("{prefix}-")),
            "invalid snapshot value for {pin}"
        );
        self.next.versions.insert(pin, actual.clone());
        Ok(format!("{base}/{name}-{actual}{suffix}.{ext}"))
    }
}
