//! Option arrays for commands that don't already have a stage or runtime parser.
//! Coordinates, input files and deployment operations always come from argv.
use super::{Config, config_path, project};
use std::{ffi::OsString, fs, path::PathBuf};

fn option(action: &str, flag: &str) -> Option<(&'static str, bool)> {
    Some(match (action, flag) {
        ("init", "--package-name") => ("package", true),
        ("init", "--type") => ("type", true),
        ("add" | "remove" | "update" | "outdated", "--dev" | "--build" | "--peer") => {
            ("section", false)
        }
        ("update" | "outdated", "--latest") => ("latest", false),
        ("build", "--keep-locale") => ("keep-locale", true),
        ("build", "--target") => ("target", true),
        ("build" | "publish", "--with-sources") => ("sources", false),
        ("build" | "publish", "--with-javadoc") => ("javadoc", false),
        (
            "install" | "add" | "remove" | "update" | "outdated" | "tree" | "build" | "publish",
            "--offline",
        ) => ("offline", false),
        ("install" | "tree" | "build" | "publish", "--locked") => ("locked", false),
        ("clean" | "publish", "--dry-run") => ("dry-run", false),
        ("publish", "--central") => ("destination", false),
        ("publish", "--repository") => ("destination", true),
        ("publish", "--group-id") => ("group", true),
        ("publish", "--artifact-id") => ("artifact", true),
        ("publish", "--version") => ("version", true),
        ("publish", "--signing-key") => ("signing-key", true),
        ("publish", "--bundle") => ("bundle", true),
        _ => return None,
    })
}

fn split<'a>(action: &str, arg: &'a str) -> (&'a str, Option<&'a str>) {
    if matches!(action, "init" | "build")
        && let Some((name, value)) = arg.split_once('=')
    {
        return (name, Some(value));
    }
    (arg, None)
}

fn merge(action: &str, defaults: Vec<String>, cli: &[OsString]) -> Result<Vec<OsString>, String> {
    let mut overrides = std::collections::HashSet::new();
    for arg in cli.iter().filter_map(|s| s.to_str()) {
        let (flag, _) = split(action, arg);
        if let Some((key, _)) = option(action, flag) {
            overrides.insert(key);
        }
        if action == "publish" && flag == "--repository" {
            overrides.extend(["signing-key", "bundle"]);
        }
    }
    let mut result = Vec::new();
    let mut args = defaults.into_iter();
    while let Some(arg) = args.next() {
        let (flag, inline) = split(action, &arg);
        let (key, takes_value) = option(action, flag)
            .ok_or_else(|| format!("{action}: unsupported default option {flag:?}"))?;
        let value = if takes_value {
            Some(
                inline
                    .map(str::to_owned)
                    .or_else(|| args.next())
                    .filter(|v| !v.is_empty() && !v.starts_with('-') && !v.contains('\0'))
                    .ok_or_else(|| format!("{action}: {flag} requires a value"))?,
            )
        } else if inline.is_some() {
            return Err(format!("{action}: unexpected value for {flag}"));
        } else {
            None
        };
        if !overrides.contains(key) {
            result.push(OsString::from(flag));
            result.extend(value.map(OsString::from));
        }
    }
    Ok(result)
}

pub(super) fn expand(
    action: &str,
    mut path: Option<PathBuf>,
    mut args: impl Iterator<Item = OsString>,
    use_defaults: bool,
) -> Result<Vec<OsString>, String> {
    let mut cli = vec![];
    while let Some(arg) = args.next() {
        if let Some(file) = config_path(&arg, &mut args)? {
            if path.replace(file).is_some() {
                return Err("specify --config only once".into());
            }
        } else {
            cli.push(arg);
        }
    }
    let mut result = vec![OsString::from(action)];
    if action != "init"
        && let Some(file) = &path
    {
        result.extend([OsString::from("--config"), file.as_os_str().to_owned()]);
    }
    let skip = cli.iter().any(|arg| {
        matches!(arg.to_str(), Some("--help" | "-h"))
            || action == "publish"
                && matches!(arg.to_str(), Some("--status" | "--release" | "--drop"))
    });
    if use_defaults && !skip && (action != "init" || path.is_some()) {
        let path = path.unwrap_or_else(project::default_config);
        let load = || {
            let cfg = Config::parse(&fs::read(&path).map_err(|e| e.to_string())?)?;
            let tokens = match action {
                "init" => cfg.init,
                "install" => cfg.install,
                "add" => cfg.add,
                "remove" => cfg.remove,
                "tree" => cfg.tree,
                "outdated" => cfg.outdated,
                "update" => cfg.update,
                "clean" => cfg.clean,
                "publish" => cfg.publish,
                "build" => cfg.build.args,
                "compile" | "jar" | "wasm" | "aot" | "native" => {
                    return Ok(cfg
                        .stage_flags
                        .into_iter()
                        .filter(|(stage, _)| *stage == action)
                        .map(|(_, flag)| OsString::from(flag))
                        .collect());
                }
                _ => unreachable!(),
            };
            merge(action, tokens, &cli)
        };
        result.extend(load().map_err(|e| format!("{}: {e}", path.display()))?);
    }
    result.extend(cli);
    Ok(result)
}
