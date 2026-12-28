//! Project dependency edits and resolution without invoking a compiler.
use super::{build_dependencies, coordinate, resolver, test_dependencies};
use crate::cli_config::{Config, config_path};
use anyhow::{Context, Result, bail, ensure};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{ffi::OsString, fs, io::Write, path::Path, process::ExitCode};

const HELP: &str = "Usage: unjw install [--config FILE] [--offline] [--locked]
       unjw install [--config FILE] [--offline] [--dev | --build | --peer] groupId:artifactId[:version]
       unjw tree [--config FILE] [--offline] [--locked]
       unjw uninstall [--config FILE] [--offline] [--dev | --build | --peer] groupId:artifactId
       unjw update [--latest] [--config FILE] [--offline] [--dev | --build | --peer] [groupId:artifactId]
       unjw outdated [--latest] [--config FILE] [--offline] [--dev | --build | --peer] [groupId:artifactId]
Use tree to display resolved dependencies without changing project files.
Use outdated to preview updates without changing project files.
Update saves versions to the project config and refreshes unjw.lock.
Use --latest to cross major versions and replace ranges with the latest release.
Without a package, install resolves project dependencies without compiling.
Use --dev for devDependencies, --build for buildDependencies or --peer for peerDependencies.
Use :latest to track releases or :exclude to exclude a module from all paths.
Omit the version to use an existing declaration,
dependencyManagement or the release from Maven repository metadata.";

pub(crate) fn install(
    action: &str,
    mut args: impl Iterator<Item = OsString>,
) -> Result<ExitCode, String> {
    let mut file = None;
    let mut package = None;
    let mut offline = false;
    let mut locked = false;
    let mut section = None;
    let mut latest = false;
    while let Some(arg) = args.next() {
        if let Some(path) = config_path(&arg, &mut args)? {
            if file.replace(path).is_some() {
                return Err("specify --config only once".into());
            }
        } else if arg == "--help" || arg == "-h" {
            return crate::show_help(HELP);
        } else if arg == "--offline" {
            offline = true;
        } else if arg == "--locked" {
            locked = true;
        } else if arg == "--latest" && matches!(action, "update" | "outdated") {
            latest = true;
        } else if arg == "--dev" || arg == "--build" || arg == "--peer" {
            let selected = if arg == "--dev" {
                "devDependencies"
            } else if arg == "--build" {
                "buildDependencies"
            } else {
                "peerDependencies"
            };
            if section.replace(selected).is_some() {
                return Err("choose only one of --dev, --build and --peer".into());
            }
        } else if arg.to_string_lossy().starts_with('-') || package.is_some() {
            return Err(format!(
                "unexpected argument {}\n{HELP}",
                arg.to_string_lossy()
            ));
        } else {
            package = Some(
                arg.into_string()
                    .map_err(|_| "expected a Maven coordinate")?,
            );
        }
    }
    let remove = action == "uninstall";
    if (action == "tree" && (package.is_some() || section.is_some()))
        || (package.is_none() && (remove || (section.is_some() && action == "install")))
        || (locked && (package.is_some() || !matches!(action, "install" | "tree")))
    {
        return Err(HELP.into());
    }
    let file = file.unwrap_or_else(super::default_config);
    execute(
        &file,
        package.as_deref(),
        action,
        section,
        offline,
        locked,
        latest,
    )
    .map_err(|err| format!("{}: {err:#}", file.display()))?;
    if matches!(action, "update" | "outdated" | "tree") {
        return Ok(ExitCode::SUCCESS);
    }
    match package {
        Some(name) if remove => println!("Removed {name}"),
        Some(name) => println!("Installed {name}"),
        None => println!("Installed project dependencies"),
    }
    Ok(ExitCode::SUCCESS)
}

// Maven breaks equal-depth dependency ties by declaration order. Preserve the
// order of all dependency sections, including BOM imports, across JSON edits.
#[derive(Deserialize, Serialize)]
#[serde(untagged)]
enum Section {
    Map(IndexMap<String, Value>),
    Other(Value),
}

fn edit(
    bytes: &[u8],
    cfg: &Config,
    root: &Path,
    package: &str,
    remove: bool,
    section: &str,
    offline: bool,
) -> Result<Option<Vec<u8>>> {
    let parts: Vec<_> = package.split(':').collect();
    let (key, version) = match parts.as_slice() {
        [group, name] => (format!("{group}:{name}"), None),
        [group, name, v] if !remove && !v.is_empty() => (format!("{group}:{name}"), Some(*v)),
        _ => bail!(
            "expected Maven groupId:artifactId{}",
            if remove { "" } else { "[:version]" }
        ),
    };
    ensure!(coordinate(&key), "invalid Maven coordinate {package}");
    let mut document: IndexMap<String, Section> = serde_json::from_slice(bytes)?;
    let Section::Map(deps) = document
        .entry(section.to_owned())
        .or_insert_with(|| Section::Map(IndexMap::new()))
    else {
        bail!("{section} must be an object");
    };
    if remove {
        ensure!(
            deps.shift_remove(&key).is_some(),
            "{key} is not a direct dependency in {section}"
        );
        if section == "buildDependencies" && deps.is_empty() {
            document.shift_remove("processors");
        }
    } else if let Some(current) = deps.get_mut(&key) {
        let Some(version) = version else {
            return Ok(None);
        };
        let value = match current {
            Value::String(_) => current,
            Value::Object(fields) => fields.entry("version").or_insert(Value::Null),
            _ => bail!("multiple variants of {key}, edit {section} explicitly"),
        };
        if value.as_str() == Some(version) {
            return Ok(None);
        }
        *value = json!(version);
    } else {
        let selected = match version {
            Some(v) => Some(v.to_owned()),
            None => resolver::default_version(
                root,
                cfg.build.repositories.clone(),
                &cfg.management,
                &key,
                offline,
            )?,
        };
        deps.insert(
            key,
            selected.map(Value::String).unwrap_or_else(|| json!({})),
        );
    }
    let mut result = serde_json::to_vec_pretty(&document)?;
    result.push(b'\n');
    Ok(Some(result))
}

fn execute(
    file: &Path,
    package: Option<&str>,
    action: &str,
    section: Option<&str>,
    offline: bool,
    locked: bool,
    latest: bool,
) -> Result<()> {
    let path = std::path::absolute(file)?;
    let root = path.parent().context("missing project directory")?;
    let bytes = fs::read(&path)?;
    let mut cfg = Config::parse(&bytes).map_err(anyhow::Error::msg)?;
    let mut config_update = None;
    let mut plan = None;
    let changed = if matches!(action, "update" | "outdated") {
        let mut updates =
            resolver::Updates::new(root, cfg.build.repositories.clone(), offline, latest)?;
        let changed = update_versions(&bytes, &mut updates, section, package, &cfg.excluded)?;
        if action == "outdated" {
            updates.report();
            return Ok(());
        }
        plan = Some(updates);
        changed
    } else if let Some(package) = package {
        edit(
            &bytes,
            &cfg,
            root,
            package,
            action == "uninstall",
            section.unwrap_or("dependencies"),
            offline,
        )?
    } else {
        None
    };
    if let Some(changed) = changed {
        cfg = Config::parse(&changed).map_err(anyhow::Error::msg)?;
        let mut temp = tempfile::NamedTempFile::new_in(root)?;
        temp.write_all(&changed)?;
        temp.as_file()
            .set_permissions(fs::metadata(&path)?.permissions())?;
        config_update = Some(temp);
    }

    let (tests, has_dev) =
        test_dependencies(cfg.dependencies.clone(), cfg.dev_dependencies, &cfg.build_dependencies);
    let (app, processors) = build_dependencies(cfg.dependencies, cfg.build_dependencies);
    let mut trees = Vec::new();
    let mut lock = resolver::ProjectLock::read(root, locked)?;
    let has_processors = !processors.0.is_empty();
    for (graph, label, deps, enabled) in [
        (resolver::Graph::Application, "Application", app, true),
        (resolver::Graph::Tests, "Tests", tests, has_dev),
        (
            resolver::Graph::Processors,
            "Annotation processors",
            processors,
            has_processors,
        ),
    ] {
        if action == "tree" {
            if enabled {
                let tree = resolver::tree(
                    root,
                    cfg.build.repositories.clone(),
                    deps,
                    &cfg.management,
                    &mut lock,
                    graph,
                    locked,
                    offline,
                )
                .with_context(|| format!("resolving {label}"))?;
                trees.push(format!("{label}\n{tree}"));
            }
            continue;
        }
        if !enabled {
            continue;
        }
        ensure!(
            path != root.join("unjw.lock"),
            "configuration cannot be a lock file"
        );
        let paths = lock
            .resolve(
                root,
                cfg.build.repositories.clone(),
                deps,
                &cfg.management,
                graph,
                locked,
                offline,
                plan.as_ref(),
            )
            .with_context(|| format!("resolving {label}"))?;
        if graph == resolver::Graph::Processors {
            ensure!(!paths.runtime.is_empty(), "empty annotation processor path");
        }
    }
    if action == "tree" {
        if let Some(project) = cfg.project {
            println!("{}", project.name);
        }
        print!("{}", trees.join("\n"));
        return Ok(());
    }
    // Resolve every graph before publishing any changes. A missing artifact
    // or checksum failure must leave both the config and lock untouched.
    ensure!(
        fs::read(&path)? == bytes,
        "configuration changed during installation"
    );
    lock.prune(has_dev, has_processors, locked)?;
    lock.save(root)?;
    if let Some(temp) = config_update {
        temp.persist(path)?;
    }
    if let Some(plan) = plan {
        plan.report();
    }
    Ok(())
}

fn update_versions(
    bytes: &[u8],
    plan: &mut resolver::Updates,
    only: Option<&str>,
    package: Option<&str>,
    excluded: &std::collections::HashSet<String>,
) -> Result<Option<Vec<u8>>> {
    if let Some(key) = package {
        ensure!(coordinate(key), "expected groupId:artifactId");
    }
    let mut document: IndexMap<String, Section> = serde_json::from_slice(bytes)?;
    let mut found = false;
    let mut changed = false;
    for section in [
        "dependencies",
        "devDependencies",
        "buildDependencies",
        "peerDependencies",
        "dependencyManagement",
    ] {
        if only.is_some_and(|s| s != section) {
            continue;
        }
        let Some(Section::Map(entries)) = document.get_mut(section) else {
            continue;
        };
        for (key, value) in entries {
            if package.is_some_and(|target| key != target) {
                continue;
            }
            found = true;
            if excluded.contains(key) {
                continue;
            }
            let variants = match value {
                Value::Array(values) => values.as_mut_slice(),
                one => std::slice::from_mut(one),
            };
            for variant in variants {
                let version = match variant {
                    Value::String(v) => v,
                    Value::Object(fields) => {
                        // Keep managed dependencies versionless. Update their
                        // management entry or imported BOM at its declaration.
                        let Some(Value::String(v)) = fields.get_mut("version") else {
                            continue;
                        };
                        v
                    }
                    _ => bail!("invalid declaration for {key}"),
                };
                if !version.is_empty()
                    && let Some(next) = plan.candidate(section, key, version)?
                {
                    *version = next;
                    changed = true;
                }
            }
        }
    }
    if let Some(key) = package {
        ensure!(found, "{key} is not declared in the selected dependencies");
    }
    plan.refresh_pins()?;
    if !changed {
        return Ok(None);
    }
    let mut result = serde_json::to_vec_pretty(&document)?;
    result.push(b'\n');
    Ok(Some(result))
}
