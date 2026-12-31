//! Maven unique snapshots. Publish immutable artifacts before updating the
//! mutable indexes. Old timestamped builds remain usable by locked consumers.
use super::super::resolver::{
    pom::{child, text},
    version::compare,
};
use super::*;
use fastxml::XmlRoNode;
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Write as _,
};

pub(super) struct Snapshot {
    pub value: String,
    timestamp: String,
    build: u32,
    prior: Option<XmlRoNode>,
    index: Option<XmlRoNode>,
}

impl Publication {
    fn index(&self, dir: &str) -> Result<Option<XmlRoNode>> {
        let path = format!("{dir}/maven-metadata.xml");
        let bytes = if self.repository.starts_with("https://") {
            if self.dry_run {
                return Ok(None);
            }
            let request = Request::get(format!("{}/{path}", self.repository)).body(Vec::new())?;
            let Some(bytes) = send(request, self.central)? else {
                return Ok(None);
            };
            bytes
        } else {
            match fs::read(Path::new(&self.repository).join(&path)) {
                Ok(bytes) => bytes,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
                Err(e) => return Err(e.into()),
            }
        };
        ensure!(
            !std::str::from_utf8(&bytes)?.contains("<!DOCTYPE"),
            "DTD forbidden in {path}"
        );
        let doc = fastxml::Parser::from_reader(bytes.as_slice()).parse()?;
        let root = doc.get_root_element_ro()?;
        ensure!(
            root.get_name() == "metadata"
                && text(&root, "groupId").is_none_or(|v| v == self.group)
                && text(&root, "artifactId").is_none_or(|v| v == self.artifact)
                && text(&root, "version").is_none_or(|v| v == self.version),
            "invalid metadata at {path}"
        );
        Ok(Some(
            child(&root, "versioning").context("missing Maven versioning")?,
        ))
    }

    pub(super) fn snapshot(&self, dir: &str, prefix: &str) -> Result<Snapshot> {
        let prior = self.index(dir)?;
        let index = self.index(dir.rsplit_once('/').unwrap().0)?;
        let timestamp = jiff::Timestamp::now().strftime("%Y%m%d.%H%M%S").to_string();
        let build = prior
            .as_ref()
            .and_then(|v| child(v, "snapshot"))
            .and_then(|v| text(&v, "buildNumber"))
            .map(|v| v.parse::<u32>())
            .transpose()?
            .unwrap_or(0)
            .checked_add(1)
            .context("snapshot build number overflow")?;
        Ok(Snapshot {
            value: format!("{prefix}-{timestamp}-{build}"),
            timestamp,
            build,
            prior,
            index,
        })
    }

    pub(super) fn publish_snapshot(
        &self,
        dir: &str,
        snapshot: Snapshot,
        files: &[(String, &Path)],
    ) -> Result<()> {
        let Snapshot {
            value,
            timestamp,
            build,
            prior,
            index,
        } = snapshot;
        let updated = timestamp.replace('.', "");
        let mut entries = BTreeMap::new();
        if let Some(old) = prior.and_then(|v| child(&v, "snapshotVersions")) {
            for entry in old.get_child_elements() {
                let ext = text(&entry, "extension").context("missing snapshot extension")?;
                let class = text(&entry, "classifier").unwrap_or_default();
                let version = text(&entry, "value").context("missing snapshot value")?;
                let date = text(&entry, "updated").unwrap_or_else(|| updated.clone());
                ensure!(
                    component(&ext)
                        && (class.is_empty() || component(&class))
                        && component(&version)
                        && component(&date),
                    "invalid snapshot entry"
                );
                entries.insert((ext, class), (version, date));
            }
        }
        let stem = format!("{}-{value}", self.artifact);
        for (file, _) in files {
            let (name, ext) = file.rsplit_once('.').unwrap();
            let class = name.strip_prefix(&stem).unwrap().trim_start_matches('-');
            entries.insert(
                (ext.to_owned(), class.to_owned()),
                (value.clone(), updated.clone()),
            );
        }
        let header = format!(
            r#"<metadata modelVersion="1.1.0"><groupId>{}</groupId><artifactId>{}</artifactId>"#,
            self.group, self.artifact
        );
        let mut xml = format!(
            "{header}<version>{}</version><versioning><snapshot><timestamp>{timestamp}</timestamp><buildNumber>{build}</buildNumber></snapshot><lastUpdated>{updated}</lastUpdated><snapshotVersions>",
            self.version
        );
        for ((ext, class), (v, date)) in entries {
            xml.push_str("<snapshotVersion>");
            if !class.is_empty() {
                write!(xml, "<classifier>{class}</classifier>")?;
            }
            write!(
                xml,
                "<extension>{ext}</extension><value>{v}</value><updated>{date}</updated></snapshotVersion>"
            )?;
        }
        xml.push_str("</snapshotVersions></versioning></metadata>\n");
        let mut versions = BTreeSet::from([self.version.clone()]);
        let mut top = format!("{header}<versioning><latest>{}</latest>", self.version);
        if let Some(old) = index {
            if let Some(release) = text(&old, "release").filter(|s| !s.is_empty()) {
                ensure!(component(&release), "invalid Maven release");
                write!(top, "<release>{release}</release>")?;
                versions.insert(release);
            }
            if let Some(list) = child(&old, "versions") {
                for entry in list.get_child_elements() {
                    let v = entry.get_content().context("invalid Maven version")?;
                    ensure!(component(v.trim()), "invalid Maven version");
                    versions.insert(v.trim().to_owned());
                }
            }
        }
        let mut versions = versions.into_iter().collect::<Vec<_>>();
        versions.sort_by(|a, b| compare(a, b));
        top.push_str("<versions>");
        for version in versions {
            write!(top, "<version>{version}</version>")?;
        }
        write!(
            top,
            "</versions><lastUpdated>{updated}</lastUpdated></versioning></metadata>\n"
        )?;
        for (name, path) in files {
            self.write_snapshot(&format!("{dir}/{name}"), fs::read(path)?, false)?;
        }
        self.write_snapshot(&format!("{dir}/maven-metadata.xml"), xml.into_bytes(), true)?;
        let parent = dir.rsplit_once('/').unwrap().0;
        self.write_snapshot(
            &format!("{parent}/maven-metadata.xml"),
            top.into_bytes(),
            true,
        )
    }

    fn write_snapshot(&self, path: &str, data: Vec<u8>, mutable: bool) -> Result<()> {
        let checksums = central::checksums(&data)?;
        self.put(path, data, mutable)?;
        for (ext, digest) in checksums {
            self.put(&format!("{path}.{ext}"), digest.into_bytes(), mutable)?;
        }
        Ok(())
    }

    fn put(&self, path: &str, bytes: Vec<u8>, mutable: bool) -> Result<()> {
        let target = format!("{}/{path}", self.repository);
        if self.dry_run {
            println!("Would publish {target}");
            return Ok(());
        }
        if self.repository.starts_with("https://") {
            let mut req = Request::put(&target);
            if !mutable {
                req = req.header("if-none-match", "*");
            }
            send(req.body(bytes)?, self.central).with_context(|| format!("uploading {path}"))?;
        } else {
            let path = Path::new(&self.repository).join(path);
            let dir = path.parent().unwrap();
            fs::create_dir_all(dir)?;
            let mut file = tempfile::NamedTempFile::new_in(dir)?;
            file.write_all(&bytes)?;
            if mutable {
                file.persist(path)?;
            } else {
                file.persist_noclobber(path)?;
            }
        }
        println!("Published {target}");
        Ok(())
    }
}
