use super::{FILE, component};
use unjw::java::source_version::NameQuery;
use std::{
    env,
    ffi::OsString,
    fs::{self, OpenOptions},
    io::{self, Write},
    path::Path,
    process::ExitCode,
};

const HELP: &str = "Usage: unjw init [--config FILE] [--package-name NAME] [--type jar|war]
Create Maven source directories, unjw.config.json and missing .gitignore rules.
Use --type war to add src/main/webapp/WEB-INF. Use --config FILE to read init defaults.";

const IGNORE: &[&str] = &[
    "/target/",
    "/pom.xml.tag",
    "/pom.xml.releaseBackup",
    "/pom.xml.versionsBackup",
    "/pom.xml.next",
    "/release.properties",
    "/dependency-reduced-pom.xml",
    "/buildNumber.properties",
    "/.mvn/timing.properties",
    "/.gradle/",
    "/.kotlin/",
    "/build/",
    "/.unjw-compile/",
    "/aot-cache/",
    "/*.wasm",
    "/*.libs/",
    "*.class",
];

fn append_ignore(path: &Path) -> io::Result<()> {
    if path.is_symlink() {
        return Err(io::Error::other("cannot append to a symbolic link"));
    }
    let existing = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let newline = if existing.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let mut additions = String::new();
    for &rule in IGNORE {
        let relative = rule.trim_start_matches('/').trim_end_matches('/');
        if existing.lines().any(|line| {
            let line = line.trim_end();
            let line = if rule.ends_with('/') {
                line.trim_end_matches('/')
            } else {
                line
            };
            line == relative
                || line.strip_prefix("**/") == Some(relative)
                || (rule.starts_with('/') && line.strip_prefix('/') == Some(relative))
        }) {
            continue;
        }
        if additions.is_empty() {
            if !existing.is_empty() && !existing.ends_with('\n') {
                additions.push_str(newline);
            }
            additions.push_str("# Maven, Gradle and unjw");
            additions.push_str(newline);
        }
        additions.push_str(rule);
        additions.push_str(newline);
    }
    if !additions.is_empty() {
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?
            .write_all(additions.as_bytes())?;
    }
    Ok(())
}

pub(super) fn create(dir: &Path, package: Option<&str>, war: bool) -> Result<(), String> {
    let name = dir
        .file_name()
        .and_then(|v| v.to_str())
        .filter(|v| component(v))
        .unwrap_or("app");
    let template = serde_json::json!({
        "project": { "name": name, "mainClass": format!("{}.Main", package.unwrap_or("example")) },
        "dependencies": {},
        "devDependencies": {},
        "buildDependencies": {},
        "processors": [],
        "peerDependencies": {},
        "init": {"args": []},
        "install": {"args": []},
        "add": {"args": []},
        "remove": {"args": []},
        "tree": {"args": []},
        "update": {"args": []},
        "outdated": {"args": []},
        "publish": {"args": []},
        "clean": {"args": []},
        "run": {"args": []},
        "test": {"args": []},
        "compile": {"args": ["--release", "25", "-encoding", "UTF-8"]},
        "jar": {"args": []},
        "wasm": {"args": []},
        "aot": {"args": []},
        "native": {"args": []},
        "build": { "args": [], "outputDir": "build", "targets": ["aot"] }
    });
    if dir.join(FILE).exists() {
        return Err(format!("{FILE} already exists"));
    }
    let mut directories = Vec::new();
    for root in ["src/main", "src/test"] {
        let mut java = dir.join(root).join("java");
        if let Some(name) = package {
            java.extend(name.split('.'));
        }
        directories.push(java);
        directories.push(dir.join(root).join("resources"));
    }
    if war {
        directories.push(dir.join("src/main/webapp/WEB-INF"));
    }
    for path in directories {
        fs::create_dir_all(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    let ignore = dir.join(".gitignore");
    append_ignore(&ignore).map_err(|e| format!("{}: {e}", ignore.display()))?;
    let path = dir.join(FILE);
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    writeln!(output, "{template:#}").map_err(|e| format!("{}: {e}", path.display()))
}

pub(crate) fn init(mut args: impl Iterator<Item = OsString>) -> Result<ExitCode, String> {
    let mut package = None;
    let mut kind = None;
    while let Some(arg) = args.next() {
        let arg = arg.to_str().ok_or(HELP)?;
        if matches!(arg, "--help" | "-h") {
            return crate::show_help(HELP);
        }
        let (flag, inline) = arg
            .split_once('=')
            .map_or((arg, None), |(k, v)| (k, Some(v)));
        let option = match flag {
            "--package-name" => &mut package,
            "--type" => &mut kind,
            _ => return Err(format!("unexpected argument {arg}\n{HELP}")),
        };
        let value = inline
            .map(str::to_owned)
            .or_else(|| args.next()?.into_string().ok())
            .ok_or(HELP)?;
        if option.replace(value).is_some() {
            return Err(format!("specify {flag} only once"));
        }
    }
    let war = match kind.as_deref() {
        None | Some("jar") => false,
        Some("war") => true,
        _ => return Err("expected --type jar or --type war".into()),
    };
    if let Some(name) = &package {
        let units: Vec<_> = name.encode_utf16().collect();
        if name.chars().any(char::is_control)
            || NameQuery::Qualified.check(&units, 25, 25) != Some(true)
        {
            return Err(format!("invalid Java package name {name:?}"));
        }
    }
    create(
        &env::current_dir().map_err(|e| e.to_string())?,
        package.as_deref(),
        war,
    )?;
    println!("Created {FILE} and prepared the Maven source directories.");
    Ok(ExitCode::SUCCESS)
}
