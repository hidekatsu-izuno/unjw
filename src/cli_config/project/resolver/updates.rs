//! Metadata-only planning shared by update and outdated.
use super::*;
use std::collections::BTreeSet;

pub(in crate::cli_config::project) struct Updates {
    query: Resolver,
    latest: bool,
    floating: HashSet<(String, String)>,
    pins: HashMap<Graph, BTreeMap<String, String>>,
    changes: BTreeSet<(String, String, String, String)>,
    unavailable: BTreeSet<String>,
    newer: BTreeSet<(String, String, String)>,
}

impl Updates {
    pub(in crate::cli_config::project) fn new(
        root: &Path,
        repositories: Option<Vec<String>>,
        offline: bool,
        latest: bool,
    ) -> Result<Self> {
        let mut query = open(
            root,
            repositories,
            ProjectLock::read(root, false)?.application,
            false,
            offline,
        )?;
        // Metadata lookups must ignore existing pins, while actual downloads
        // continue to verify immutable files against their original hashes.
        query.previous.versions.clear();
        Ok(Self {
            query,
            latest,
            floating: HashSet::new(),
            pins: HashMap::new(),
            changes: BTreeSet::new(),
            unavailable: BTreeSet::new(),
            newer: BTreeSet::new(),
        })
    }

    pub(in crate::cli_config::project) fn candidate(
        &mut self,
        section: &str,
        key: &str,
        current: &str,
    ) -> Result<Option<String>> {
        let range = current.starts_with(['[', '(']);
        if current == "latest" || (!self.latest && (range || current.ends_with("-SNAPSHOT"))) {
            self.floating.insert((key.to_owned(), current.to_owned()));
            return Ok(None);
        }
        let Some(release) = self.query.release(key)? else {
            self.unavailable.insert(key.to_owned());
            return Ok(None);
        };
        let next = if self.latest {
            release
        } else {
            let within = self.query.release_for(key, Some(current))?;
            if version::compare(&release, current).is_gt() && within.as_ref() != Some(&release) {
                self.newer.insert((key.into(), current.into(), release));
            }
            let Some(next) = within else { return Ok(None) };
            next
        };
        if range || version::compare(&next, current).is_gt() {
            self.changes
                .insert((key.into(), current.into(), next.clone(), section.into()));
            return Ok(Some(next));
        }
        Ok(None)
    }

    pub(in crate::cli_config::project) fn refresh_pins(&mut self) -> Result<()> {
        if self.floating.is_empty() {
            return Ok(());
        }
        let project = ProjectLock::read(&self.query.root, false)?;
        for (graph, lock) in [
            (Graph::Application, Some(project.application)),
            (Graph::Tests, project.tests),
            (Graph::Processors, project.processors),
        ] {
            let Some(lock) = lock else { continue };
            for (pin, current) in lock.versions {
                let mut parts = pin.splitn(3, ':');
                let (Some(group), Some(artifact), Some(spec)) =
                    (parts.next(), parts.next(), parts.next())
                else {
                    continue;
                };
                let key = format!("{group}:{artifact}");
                if spec == "latest" {
                    if !self.floating.contains(&(key.clone(), spec.to_owned())) {
                        continue;
                    }
                    if self.query.release(&key)?.is_none() {
                        self.unavailable.insert(key);
                        continue;
                    }
                    self.query.version(&key, spec)?;
                } else if spec.starts_with(['[', '(']) {
                    // Respect the full intersection, including transitive limits.
                    let ranges: Vec<String> = spec.split('&').map(str::to_owned).collect();
                    if !ranges
                        .iter()
                        .any(|r| self.floating.contains(&(key.clone(), r.clone())))
                    {
                        continue;
                    }
                    self.query.intersection(&key, &ranges)?;
                } else {
                    let mut suffix = spec.splitn(3, ':');
                    let (Some(version), Some(ext), Some(classifier)) =
                        (suffix.next(), suffix.next(), suffix.next())
                    else {
                        continue;
                    };
                    if !self.floating.contains(&(key.clone(), version.to_owned())) {
                        continue;
                    }
                    self.query.artifact(
                        &key,
                        version,
                        (!classifier.is_empty()).then_some(classifier),
                        ext,
                    )?;
                }
                let next = self
                    .query
                    .next
                    .versions
                    .get(&pin)
                    .context("missing refreshed Maven version")?;
                if version::compare(next, &current).is_gt() && !next.ends_with("-SNAPSHOT") {
                    self.changes
                        .insert((key, current, next.clone(), graph.label().into()));
                    self.pins
                        .entry(graph)
                        .or_default()
                        .insert(pin, next.clone());
                }
            }
        }
        Ok(())
    }

    pub(super) fn apply(&self, graph: Graph, pins: &mut BTreeMap<String, String>) {
        if let Some(changes) = self.pins.get(&graph) {
            pins.extend(changes.clone());
        }
    }

    pub(in crate::cli_config::project) fn report(&self) {
        for key in &self.unavailable {
            eprintln!("Skipped {key}: no release metadata");
        }
        if self.changes.is_empty() && self.newer.is_empty() {
            println!("No updates found");
        } else {
            println!("Package\tCurrent\tCandidate\tSource");
            for (key, current, next) in &self.newer {
                println!("{key}\t{current}\t{next}\tavailable with --latest");
            }
            for (key, current, next, source) in &self.changes {
                println!("{key}\t{current}\t{next}\t{source}");
            }
        }
    }
}
