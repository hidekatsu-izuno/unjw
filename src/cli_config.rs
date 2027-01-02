//! Load command defaults only for a bare command or a leading --.
//! Application arguments after the guest delimiter are never parsed as options.
pub(super) mod project;
mod project_args;

use serde::Deserialize;
use std::{
    collections::HashSet,
    ffi::{OsStr, OsString},
    fs,
    path::PathBuf,
};

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Config {
    project: Option<project::Project>,
    #[serde(skip)]
    excluded: HashSet<String>,
    #[serde(skip)]
    stage_flags: Vec<(&'static str, String)>,
    dependencies: project::Dependencies,
    #[serde(rename = "dependencyManagement")]
    management: project::Dependencies,
    #[serde(rename = "devDependencies")]
    dev_dependencies: project::Dependencies,
    processors: Vec<String>,
    #[serde(rename = "buildDependencies")]
    build_dependencies: project::Dependencies,
    #[serde(rename = "peerDependencies")]
    peer_dependencies: project::Dependencies,
    #[serde(deserialize_with = "command_args")]
    init: Vec<String>,
    #[serde(deserialize_with = "command_args")]
    install: Vec<String>,
    #[serde(deserialize_with = "command_args")]
    add: Vec<String>,
    #[serde(deserialize_with = "command_args")]
    remove: Vec<String>,
    #[serde(deserialize_with = "command_args")]
    tree: Vec<String>,
    #[serde(deserialize_with = "command_args")]
    outdated: Vec<String>,
    #[serde(deserialize_with = "command_args")]
    update: Vec<String>,
    #[serde(deserialize_with = "command_args")]
    clean: Vec<String>,
    #[serde(deserialize_with = "command_args")]
    publish: Vec<String>,
    #[serde(deserialize_with = "command_args")]
    test: Vec<String>,
    #[serde(deserialize_with = "command_object")]
    build: project::Build,
    #[serde(deserialize_with = "command_args")]
    compile: Vec<String>,
    #[serde(deserialize_with = "command_args")]
    jar: Vec<String>,
    #[serde(deserialize_with = "command_args")]
    wasm: Vec<String>,
    #[serde(deserialize_with = "command_args")]
    aot: Vec<String>,
    #[serde(deserialize_with = "command_args")]
    native: Vec<String>,
    #[serde(deserialize_with = "command_args")]
    run: Vec<String>,
}

// Serde's derived struct visitor also accepts positional arrays, including [].
// Require a map even for a command with no saved options.
fn command_object<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    struct Object<T>(std::marker::PhantomData<T>);
    impl<'de, T: Deserialize<'de>> serde::de::Visitor<'de> for Object<T> {
        type Value = T;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str(r#"a subcommand object such as {"args": []}"#)
        }
        fn visit_map<M: serde::de::MapAccess<'de>>(self, map: M) -> Result<T, M::Error> {
            T::deserialize(serde::de::value::MapAccessDeserializer::new(map))
        }
    }
    deserializer.deserialize_map(Object(std::marker::PhantomData))
}

fn command_args<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Command {
        #[serde(default)]
        args: Vec<String>,
    }
    let command: Command = command_object(deserializer)?;
    Ok(command.args)
}

impl Config {
    fn parse(bytes: &[u8]) -> Result<Self, String> {
        Self::parse_project(bytes, None)
    }

    fn parse_project(bytes: &[u8], skip: Option<&str>) -> Result<Self, String> {
        if bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
            return Err("expected a JSON object".into());
        }
        let mut cfg: Self = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        // Project stage switches belong to the dependency resolver, not javac,
        // the JAR writer or the standalone Wasm/native command parsers.
        for (stage, options) in [
            ("compile", &mut cfg.compile),
            ("jar", &mut cfg.jar),
            ("wasm", &mut cfg.wasm),
            ("aot", &mut cfg.aot),
            ("native", &mut cfg.native),
        ] {
            if skip == Some(stage) {
                options.clear();
                continue;
            }
            let mut value = false;
            options.retain(|arg| {
                if std::mem::take(&mut value) {
                    return true;
                }
                if matches!(arg.as_str(), "--offline" | "--locked") {
                    cfg.stage_flags.push((stage, arg.clone()));
                    return false;
                }
                let action = if stage == "wasm" { "compile" } else { stage };
                value = kind(action, arg).is_some_and(|spec| spec.takes_value(arg))
                    || stage == "aot" && arg == "--aot-cache-dir";
                true
            });
        }
        cfg.apply_exclusions();
        cfg.validate_processors()?;
        cfg.dependencies
            .add_peers(std::mem::take(&mut cfg.peer_dependencies))?;
        if cfg
            .compile
            .iter()
            .any(|s| s.contains('\0') || s == "--config" || s == "--listen")
        {
            return Err("invalid compile option".into());
        }
        if !cfg.wasm.iter().any(|s| s == "--java-version") {
            if let Some(release) = cfg
                .compile
                .windows(2)
                .find(|w| w[0] == "--release")
                .map(|w| w[1].as_str())
                .or_else(|| {
                    cfg.compile
                        .iter()
                        .find_map(|s| s.strip_prefix("--release="))
                })
            {
                cfg.wasm
                    .extend(["--java-version".into(), release.to_owned()]);
            }
        }
        if cfg.compile.iter().any(|s| s == "--enable-preview")
            && !cfg.wasm.iter().any(|s| s == "--enable-preview")
        {
            cfg.wasm.push("--enable-preview".into());
        }
        Ok(cfg)
    }
}

// Single source of truth for static CLI options and shared help lines.
const COMPILE: u8 = 1 << 0;
const NATIVE: u8 = 1 << 1;
const RUN: u8 = 1 << 2;
const TEST: u8 = 1 << 3;

const OUTPUT: u8 = COMPILE | NATIVE;
const LAUNCHER: u8 = COMPILE | RUN;
const EXECUTION: u8 = RUN | TEST;

#[derive(Clone, Copy)]
enum Kind {
    Single(&'static str),
    Named(&'static str),
    Append,
    Flag,
}

struct OptionSpec {
    name: &'static str,
    actions: u8,
    kind: Kind,
}

const OPTIONS: &[OptionSpec] = &[
    OptionSpec {
        name: "--keep-locale",
        actions: COMPILE,
        kind: Kind::Append,
    },
    OptionSpec {
        name: "--keep-class",
        actions: COMPILE,
        kind: Kind::Append,
    },
    OptionSpec {
        name: "--session-store",
        actions: LAUNCHER,
        kind: Kind::Single("session-store"),
    },
    OptionSpec {
        name: "--cdi-xml-alternatives",
        actions: COMPILE,
        kind: Kind::Flag,
    },
    OptionSpec {
        name: "--java-version",
        actions: LAUNCHER,
        kind: Kind::Single("java-version"),
    },
    OptionSpec {
        name: "--module-path",
        actions: LAUNCHER,
        kind: Kind::Single("module-path"),
    },
    OptionSpec {
        name: "--enable-opentelemetry",
        actions: LAUNCHER,
        kind: Kind::Flag,
    },
    OptionSpec {
        name: "--disable-opentelemetry",
        actions: LAUNCHER,
        kind: Kind::Flag,
    },
    OptionSpec {
        name: "--enable-preview",
        actions: LAUNCHER,
        kind: Kind::Flag,
    },
    OptionSpec {
        name: "--keep-assertions",
        actions: LAUNCHER | TEST,
        kind: Kind::Flag,
    },
    OptionSpec {
        name: "--disable-javax-to-jakarta",
        actions: LAUNCHER,
        kind: Kind::Flag,
    },
    OptionSpec {
        name: "-o",
        actions: OUTPUT,
        kind: Kind::Single("output"),
    },
    OptionSpec {
        name: "--output",
        actions: OUTPUT,
        kind: Kind::Single("output"),
    },
    OptionSpec {
        name: "--command",
        actions: LAUNCHER,
        kind: Kind::Flag,
    },
    OptionSpec {
        name: "--servlet",
        actions: COMPILE,
        kind: Kind::Single("entrypoint"),
    },
    OptionSpec {
        name: "--entry",
        actions: COMPILE,
        kind: Kind::Single("entrypoint"),
    },
    OptionSpec {
        name: "--lifetime-report",
        actions: COMPILE,
        kind: Kind::Single("lifetime-report"),
    },
    OptionSpec {
        name: "--split-report",
        actions: COMPILE,
        kind: Kind::Single("split-report"),
    },
    OptionSpec {
        name: "--split-jar",
        actions: COMPILE,
        kind: Kind::Append,
    },
    OptionSpec {
        name: "--web",
        actions: COMPILE,
        kind: Kind::Flag,
    },
    OptionSpec {
        name: "--desktop",
        actions: COMPILE,
        kind: Kind::Flag,
    },
    OptionSpec {
        name: "--with-aot",
        actions: COMPILE,
        kind: Kind::Flag,
    },
    OptionSpec {
        name: "--wasi-http-component",
        actions: COMPILE,
        kind: Kind::Flag,
    },
    OptionSpec {
        name: "--invoke",
        actions: RUN,
        kind: Kind::Single("invoke"),
    },
    OptionSpec {
        name: "--launcher",
        actions: TEST,
        kind: Kind::Single("launcher"),
    },
    OptionSpec {
        name: "--allow-process",
        actions: EXECUTION,
        kind: Kind::Named("allow-process"),
    },
    OptionSpec {
        name: "--module",
        actions: RUN,
        kind: Kind::Named("module"),
    },
    OptionSpec {
        name: "--allow-env",
        actions: EXECUTION,
        kind: Kind::Named("env"),
    },
    OptionSpec {
        name: "--allow-incoming",
        actions: EXECUTION,
        kind: Kind::Append,
    },
    OptionSpec {
        name: "--allow-outgoing",
        actions: EXECUTION,
        kind: Kind::Append,
    },
    OptionSpec {
        name: "--allow-dir",
        actions: EXECUTION,
        kind: Kind::Named("dir"),
    },
    OptionSpec {
        name: "--trace-config-sources",
        actions: EXECUTION,
        kind: Kind::Flag,
    },
    OptionSpec {
        name: "--otlp-endpoint",
        actions: RUN,
        kind: Kind::Single("otlp-endpoint"),
    },
    OptionSpec {
        name: "--signing-key",
        actions: RUN,
        kind: Kind::Append,
    },
    OptionSpec {
        name: "--ipp-uri",
        actions: EXECUTION,
        kind: Kind::Single("ipp-uri"),
    },
    OptionSpec {
        name: "--aot-cache-dir",
        actions: EXECUTION | COMPILE,
        kind: Kind::Single("aot-cache-dir"),
    },
    OptionSpec {
        name: "--no-aot-cache",
        actions: EXECUTION,
        kind: Kind::Flag,
    },
    OptionSpec {
        name: "--max-cpus",
        actions: EXECUTION,
        kind: Kind::Single("max-cpus"),
    },
    OptionSpec {
        name: "--max-accept-languages",
        actions: RUN,
        kind: Kind::Single("max-accept-languages"),
    },
    OptionSpec {
        name: "--context-path",
        actions: RUN,
        kind: Kind::Single("context-path"),
    },
    OptionSpec {
        name: "--realm",
        actions: RUN,
        kind: Kind::Single("realm"),
    },
    OptionSpec {
        name: "--https-redirect-origin",
        actions: RUN,
        kind: Kind::Single("https-redirect-origin"),
    },
    OptionSpec {
        name: "--tls-cert",
        actions: RUN,
        kind: Kind::Single("tls-cert"),
    },
    OptionSpec {
        name: "--tls-client-ca",
        actions: RUN,
        kind: Kind::Single("tls-client-ca"),
    },
    OptionSpec {
        name: "--tls-key",
        actions: RUN,
        kind: Kind::Single("tls-key"),
    },
];

const RUN_WASM_USAGE: &str = "unjw run [--max-cpus COUNT] [--no-aot-cache] [-Dkey=value] [--allow-env NAME[=VALUE]] [--allow-dir HOST[::GUEST]] [--allow-incoming HOST[:PORT]|CIDR] [--allow-outgoing HOST[:PORT]|CIDR] [--allow-process NAME=ABSOLUTE_PATH] [--invoke EXPORT] [--module NAME=PATH] <file.wasm> [-- args...]";
const RUN_ARCHIVE_USAGE: &str = "unjw run [--max-cpus COUNT] [--no-aot-cache] [--allow-env NAME[=VALUE]] [--allow-dir HOST[::GUEST]] [--allow-incoming HOST[:PORT]|CIDR] [--allow-outgoing HOST[:PORT]|CIDR] [--java-version 8|11|17|21|25] [--enable-preview] [--keep-assertions] [--enable-opentelemetry | --disable-opentelemetry] [--disable-javax-to-jakarta] [--command] [--session-store nosql:NAMESPACE[:BEAN]] [--module-path PATHS] <app.jar|app.war> [-- args...]";
const WEB_USAGE: &str = "unjw run [--max-cpus COUNT] [--module NAME=PATH] [--no-aot-cache] [-Dkey=value] [--allow-env NAME[=VALUE]] [--allow-dir HOST[::GUEST]] [--allow-incoming HOST[:PORT]|CIDR] [--allow-outgoing HOST[:PORT]|CIDR] [--listen ADDRESS] [--context-path PATH] [--max-accept-languages COUNT] [--realm PATH] [--https-redirect-origin ORIGIN] [--tls-cert DER | --tls-cert PEM_CHAIN --tls-key PEM_KEY] [--tls-client-ca PEM_CA] <deployment.wasm>";

const NATIVE_HELP: &str = if cfg!(feature = "native-access") {
    "\nNative access build for trusted code. Java 25 accepts --illegal-native-access=allow|warn|deny (default warn)."
} else {
    ""
};

pub(crate) fn usage() -> String {
    format!(
        "\
Usage: unjw compile [javac options] [sources.java ...]
       unjw jar [--config FILE] [--with-javadoc] [--with-sources]
       unjw aot [--aot-cache-dir PATH] [app.wasm]
       unjw wasm [--keep-class PATTERN]... [--keep-locale TAG]... [--with-aot [--aot-cache-dir PATH]] [--java-version 8|11|17|21|25] [--enable-preview] [--keep-assertions] [--enable-opentelemetry | --disable-opentelemetry] [--disable-javax-to-jakarta] [--command [--module-path PATHS] | --module-path PATHS | --entry 'Class.method(I)I' | --servlet CLASS | (--web | --desktop) [--main-class=CLASS | --applet-class=CLASS]] [--session-store nosql:NAMESPACE[:BEAN]] [--cdi-xml-alternatives] [--wasi-http-component] [--split-jar [NAME=]PATTERN]... [--split-report FILE] [--lifetime-report FILE] <app.jar|app.war> [-o | --output <file.wasm>]
       unjw init [--config FILE] [--package-name NAME] [--type jar|war]
       unjw --version | -V
       unjw clean [--config FILE] [--dry-run]
       unjw publish (--repository DIR|HTTPS_URL | --central) [--version VERSION] [--dry-run]
       unjw publish --central [--bundle FILE] [--signing-key ID]
       unjw publish --central (--status ID | --release ID | --drop ID)
       unjw install [--config FILE] [--offline] [--locked]
       unjw add [--config FILE] [--offline] [--dev | --build | --peer] groupId:artifactId[:version]
       unjw tree [--config FILE] [--offline] [--locked]
       unjw remove [--config FILE] [--offline] [--dev | --build | --peer] groupId:artifactId
       unjw update [--latest] [--config FILE] [--offline] [--dev | --build | --peer] [groupId:artifactId]
       unjw outdated [--latest] [--config FILE] [--offline] [--dev | --build | --peer] [groupId:artifactId]
       unjw build [--config FILE] [--target compile|jar|wasm|aot|native]... [--keep-locale TAG]... [--offline] [--locked]
       unjw native <app.wasm> [-o | --output <executable>]
       {RUN_WASM_USAGE}
       {RUN_ARCHIVE_USAGE}
       unjw test [--config FILE] [--offline] [--locked] [--launcher CLASS] [run options] [-- args...]
       {WEB_USAGE}

Use -Djdk.util.jar.version=N or -Djdk.util.jar.enableMultiRelease=false to select a multi-release JAR view.
Use -Dloader.config.location=LOCATION to select Spring Boot PropertiesLauncher settings.
Use -Djava.system.class.loader=CLASS when compiling or directly running an executable JAR.
For Java 8, -Djava.ext.dirs=PATHS includes extension archives when compiling or running a JAR or WAR.
Use --config FILE to select unjw.config.json. With no arguments or a leading --,
load the subcommand's args defaults. Other arguments skip defaults. Example: unjw run -- app.jar -- input
JARs default to CLI and WARs to Web. Use --command to launch an executable WAR through main. Use --web for browser display. Use --desktop for Windows GUI subsystem packaging. Desktop rendering is pending.
Use --trace-config-sources to report Java configuration sources on stderr.
Use --signing-key ALIAS=CERTIFICATE.der to grant access to a Windows or macOS signing key.
Use --ipp-uri URI and --aot-cache-dir PATH with run.
Use --otlp-endpoint HTTPS_BASE_URL with run to export runtime spans for the bundled OpenTelemetry API.
Use --keep-assertions to preserve Java assertions during archive conversion.
For Wasm builds, --keep-locale retains locale data and resource bundles for the selected tags (default all).
For wasm, --keep-class matches Java binary names. Use * within a segment or ** across packages.
Runtime assertion switches are -ea[:SELECTOR], -da[:SELECTOR], -esa, and -dsa.
Module launch options are --add-modules, --add-reads, --add-exports, --add-opens, and --enable-native-access.{NATIVE_HELP}
Servlet components produced by --wasi-http-component require the unjw Servlet runtime.
Package JVM class files in a JAR or WAR before running archive commands."
    )
}

pub(crate) fn runtime_help() -> String {
    format!(
        "\
Usage: {RUN_WASM_USAGE}
       {RUN_ARCHIVE_USAGE}
       unjw test [--config FILE] [--offline] [--locked] [--launcher CLASS] [run options] [-- args...]
       {WEB_USAGE}
Use --config FILE to select unjw.config.json. With no arguments or a leading --,
load the subcommand's args defaults. Other arguments skip defaults. Example: unjw run -- app.jar -- input
run selects command, Servlet or Web AWT execution from the compiled artifact.
Use --command with an executable WAR to run its main method directly.
Use --https-redirect-origin https://HOST[:PORT] for protected Servlet requests.
An empty origin (\"\") returns just the path and query. This can loop on plain HTTP.

Use --keep-assertions to retain Java assertions when running a JAR or WAR.
Assertion switches are -ea[:SELECTOR], -da[:SELECTOR], -esa, and -dsa.
Module launch options are --add-modules, --add-reads, --add-exports, --add-opens, and --enable-native-access.{NATIVE_HELP}
For embedded commands, omitting --allow-process allows all host executables.
Use --allow-process \"\" to deny all or --allow-process NAME=ABSOLUTE_PATH to allow a specific command.
Use --trace-config-sources to report Java configuration sources on stderr.
Use --otlp-endpoint HTTPS_BASE_URL to export runtime spans for the bundled OpenTelemetry API.
Use --signing-key ALIAS=CERTIFICATE.der for standalone Java commands on Windows or macOS.
Use --ipp-uri URI to select an IPP printer and --aot-cache-dir PATH for the Linux AOT cache.
All commands use embedded Wasmtime."
    )
}

fn action_mask(action: &str) -> u8 {
    match action {
        "compile" => COMPILE,
        "native" => NATIVE,
        "run" => RUN,
        "test" => TEST,
        _ => 0,
    }
}

fn kind(action: &str, name: &str) -> Option<Kind> {
    let mask = action_mask(action);
    if mask == 0 {
        return None;
    }
    if let Some(spec) = OPTIONS
        .iter()
        .find(|spec| (spec.actions & mask) != 0 && spec.name == name)
    {
        return Some(spec.kind);
    }
    use Kind::*;
    if mask == TEST && matches!(name, "--offline" | "--locked") {
        return Some(Flag);
    }
    let runtime = (mask & (RUN | TEST)) != 0;
    let compiling = (mask & COMPILE) != 0;
    let launcher = (mask & LAUNCHER) != 0;
    Some(match name {
        s if compiling && crate::archive_property(s).is_some() => Flag,
        s if compiling
            && (s.starts_with("-Djava.ext.dirs=")
                || s.starts_with("-Djava.system.class.loader=")) =>
        {
            Flag
        }
        s if launcher && crate::is_module_option(s) => {
            if s.contains('=') {
                Flag
            } else {
                Append
            }
        }
        s if mask == COMPILE && crate::runtime_cli::browser::selector(s).is_some() => {
            Single("entrypoint")
        }
        s if runtime && (s.starts_with("-D") || crate::runtime_cli::is_assertion_switch(s)) => Flag,
        s if mask == TEST && s.starts_with("--launcher=") => Single("launcher"),
        s if mask == RUN && crate::runtime_cli::is_listen_option(s) => Single("listen"),
        _ => return None,
    })
}

type Key = (&'static str, String);

impl Kind {
    fn takes_value(&self, option: &str) -> bool {
        !matches!(self, Self::Flag)
            && !option.contains('=')
            && crate::runtime_cli::browser::selector(option).is_none()
    }

    fn key(&self, option: &str, value: Option<&str>) -> Option<Key> {
        let (group, key) = match self {
            Self::Single(group) => (*group, ""),
            Self::Named("env") if !value?.is_empty() => ("env", value?.split('=').next()?),
            Self::Named("dir") if value?.is_empty() => return None,
            Self::Named("dir") => {
                let path = value?;
                (
                    "dir",
                    path.split_once("::").map_or(path, |(_, guest)| guest),
                )
            }
            Self::Named(group) => (*group, value?.split_once('=')?.0),
            Self::Flag
                if matches!(option, "--enable-opentelemetry" | "--disable-opentelemetry") =>
            {
                ("opentelemetry", "")
            }
            Self::Flag if option == "--command" => ("entrypoint", ""),
            Self::Flag if matches!(option, "--web" | "--desktop") => ("display", ""),
            Self::Flag if option.starts_with("-D") => ("property", option[2..].split('=').next()?),
            _ => return None,
        };
        Some((group, key.to_owned()))
    }
}

fn defaults(
    action: &str,
    tokens: Vec<String>,
    overrides: &HashSet<Key>,
) -> Result<Vec<OsString>, String> {
    let mut tokens = tokens.into_iter();
    let mut result = Vec::new();
    let mut run_input = false;
    while let Some(option) = tokens.next() {
        if action == "run"
            && !run_input
            && !option.starts_with('-')
            && !option.contains('\0')
            && matches!(
                std::path::Path::new(&option)
                    .extension()
                    .and_then(OsStr::to_str),
                Some("jar" | "war" | "wasm")
            )
        {
            run_input = true;
            if !overrides.contains(&("input", String::new())) {
                result.push(option.into());
            }
            continue;
        }
        if option == "--signing-key" {
            return Err("--signing-key must be supplied directly on the command line".into());
        }
        let spec = kind(action, &option)
            .ok_or_else(|| format!("{action}: expected a supported option, got {option:?}"))?;
        let value = if spec.takes_value(&option) {
            Some(
                tokens
                    .next()
                    .ok_or_else(|| format!("{action}: {option} requires a value"))?,
            )
        } else {
            None
        };
        if option.contains('\0') || value.as_ref().is_some_and(|s| s.contains('\0')) {
            return Err(format!("{action}: NUL in option or value"));
        }
        if spec
            .key(&option, value.as_deref())
            .is_some_and(|key| overrides.contains(&key))
        {
            continue;
        }
        result.push(option.into());
        result.extend(value.map(OsString::from));
    }
    Ok(result)
}

fn config_path(
    arg: &OsStr,
    args: &mut impl Iterator<Item = OsString>,
) -> Result<Option<PathBuf>, String> {
    let path = if arg == "--config" {
        args.next().ok_or("--config requires a file path")?
    } else if let Some(path) = arg.to_str().and_then(|s| s.strip_prefix("--config=")) {
        path.into()
    } else {
        return Ok(None);
    };
    if path.is_empty() || path == "--" {
        return Err("--config requires a file path".into());
    }
    Ok(Some(path.into()))
}

#[cfg(test)]
fn expand(args: impl Iterator<Item = OsString>) -> Result<Vec<OsString>, String> {
    expand_command(args).map(|(argv, _)| argv)
}

fn is_config(arg: &OsString) -> bool {
    arg == "--config" || arg.to_str().is_some_and(|s| s.starts_with("--config="))
}

// Decide once, before project stages are lowered to "build --target ...".
// A later -- belongs to the application or test launcher.
pub(super) fn expand_command(
    args: impl Iterator<Item = OsString>,
) -> Result<(Vec<OsString>, Option<OsString>), String> {
    let mut args = args.collect::<Vec<_>>().into_iter().peekable();
    let mut path = None;
    if let Some(first) = args.next_if(is_config) {
        path = config_path(&first, &mut args)?;
    }
    let Some(action) = args.next() else {
        return Ok((Vec::new(), None));
    };
    let use_defaults = args.peek().is_none() || args.next_if(|arg| arg == "--").is_some();
    let skip = (!use_defaults).then(|| action.clone());
    let argv = expand_selected(action, path, args, use_defaults)?;
    Ok((argv, skip))
}

fn expand_selected(
    mut action: OsString,
    mut path: Option<PathBuf>,
    mut args: impl Iterator<Item = OsString> + Clone,
    use_defaults: bool,
) -> Result<Vec<OsString>, String> {
    let command = action.to_str().unwrap_or("");
    let rest = args.clone().collect::<Vec<_>>();
    let has_source = rest.iter().any(|s| {
        std::path::Path::new(s)
            .extension()
            .is_some_and(|e| e == "java")
    });
    let mut stage_args = args.clone();
    let mut with_aot = false;
    let mut project_stage = matches!(command, "compile" | "wasm" | "aot" | "native");
    while project_stage && let Some(arg) = stage_args.next() {
        if arg == "--config" {
            stage_args.next();
        } else if command == "wasm" && arg == "--keep-locale" {
            stage_args.next();
        } else if command == "wasm" && arg == "--with-aot" {
            with_aot = true;
        } else if !is_config(&arg) && arg != "--offline" && arg != "--locked" {
            project_stage = false;
        }
    }
    if command == "jar" || project_stage {
        let target = if with_aot { "aot" } else { command };
        let mut result = vec!["build".into(), "--target".into(), OsString::from(target)];
        let stage = project_args::expand(command, path, args, use_defaults)?;
        result.extend(
            stage
                .into_iter()
                .skip(1)
                .filter(|s| !with_aot || s != "--with-aot"),
        );
        return Ok(result);
    }
    if command == "compile"
        && (has_source
            || !rest
                .iter()
                .any(|s| crate::archive_kind(std::path::Path::new(s)).is_some())
                && !rest
                    .iter()
                    .any(|s| s == "--help" || s == "-h" || s == "--java-version"))
    {
        let mut result = vec![OsString::from("javac")];
        if let Some(file) = path {
            result.extend([OsString::from("--config"), file.into_os_string()]);
        }
        result.extend(args);
        return Ok(result);
    }
    if command == "aot" {
        let mut result = vec![action];
        if let Some(file) = path {
            result.extend([OsString::from("--config"), file.into_os_string()]);
        }
        result.extend(args);
        return Ok(result);
    }
    if command == "wasm" {
        action = "compile".into();
    }
    if matches!(
        action.to_str(),
        Some(
            "init"
                | "clean"
                | "publish"
                | "build"
                | "install"
                | "add"
                | "remove"
                | "update"
                | "outdated"
                | "tree"
        )
    ) {
        return project_args::expand(action.to_str().unwrap(), path, args, use_defaults);
    }
    if action == "test" {
        let mut result = vec![action];
        if let Some(file) = path {
            result.extend([OsString::from("--config"), file.into_os_string()]);
        }
        result.extend(args);
        return Ok(result);
    }
    let Some(action) = action.to_str().filter(|name| action_mask(name) != 0) else {
        return Ok(std::iter::once(action).chain(args).collect());
    };
    let mut cli = Vec::new();
    let mut overrides = HashSet::new();
    while let Some(arg) = args.next() {
        if arg == "--" {
            cli.push(arg);
            cli.extend(args);
            break;
        }
        if let Some(file) = config_path(&arg, &mut args)? {
            if path.replace(file).is_some() {
                return Err("specify --config only once".into());
            }
            continue;
        }
        if let Some(name) = arg.to_str()
            && let Some(spec) = kind(action, name)
        {
            let value = if spec.takes_value(name) {
                args.next()
            } else {
                None
            };
            if let Some(key) = spec.key(name, value.as_deref().and_then(OsStr::to_str)) {
                overrides.insert(key);
            }
            cli.push(arg);
            cli.extend(value);
        } else {
            if action == "run" && !arg.to_string_lossy().starts_with('-') {
                overrides.insert(("input", String::new()));
            }
            cli.push(arg);
        }
    }
    let mut result = vec![OsString::from(action)];
    if use_defaults {
        let path = path.or_else(|| {
            let local = project::default_config();
            local.exists().then_some(local)
        });
        if let Some(path) = path {
            let load = || -> Result<Vec<OsString>, String> {
                let bytes = fs::read(&path).map_err(|e| e.to_string())?;
                let cfg = Config::parse(&bytes)?;
                let mut selected = Vec::new();
                for (command, tokens) in [
                    ("compile", cfg.wasm),
                    ("native", cfg.native),
                    ("run", cfg.run),
                    ("test", cfg.test),
                ] {
                    let options = defaults(command, tokens, &overrides)?;
                    if command == action {
                        selected = options;
                    }
                }
                Ok(selected)
            };
            result.extend(load().map_err(|e| format!("{}: {e}", path.display()))?);
        }
    }
    result.extend(cli);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_token_as_data_does_not_load_a_file() {
        for argv in [
            vec!["run", "app.wasm", "--", "--config", "missing"],
            vec!["compile", "-o", "--config", "app.jar"],
            vec!["run", "--invoke", "--config=missing", "app.wasm"],
        ] {
            assert_eq!(expand(argv.iter().map(OsString::from)).unwrap(), argv);
        }
    }

    #[test]
    fn missing_and_duplicate_config_paths_fail() {
        for argv in [
            vec!["run", "--config"],
            vec!["--config=", "run"],
            vec!["--config", "a", "run", "--config=b"],
        ] {
            assert!(
                expand(argv.into_iter().map(OsString::from))
                    .unwrap_err()
                    .contains("--config")
            );
        }
    }

    #[test]
    fn run_overrides_match_guest_paths_and_module_names() {
        let tokens = [
            "--listen",
            "localhost:8080",
            "--allow-dir",
            "a::/data",
            "--allow-dir",
            "b::/other",
            "--module",
            "lib=old.wasm",
            "--module",
            "second=keep.wasm",
            "-ea",
        ];
        let overrides = HashSet::from([
            ("listen", String::new()),
            ("dir", "/data".into()),
            ("module", "lib".into()),
        ]);
        assert_eq!(
            defaults("run", tokens.map(String::from).into(), &overrides).unwrap(),
            [
                "--allow-dir",
                "b::/other",
                "--module",
                "second=keep.wasm",
                "-ea"
            ]
        );
    }

    #[test]
    fn all_declared_options_appear_in_help_and_resolve_for_permitted_actions() {
        let main_help = usage();
        let rt_help = runtime_help();
        for spec in OPTIONS {
            assert!(
                main_help.contains(spec.name),
                "main usage omits {}",
                spec.name
            );
            if (spec.actions & RUN) != 0 {
                assert!(
                    rt_help.contains(spec.name),
                    "runtime help omits {}",
                    spec.name
                );
            }
            for (action, bit) in [
                ("compile", COMPILE),
                ("native", NATIVE),
                ("run", RUN),
                ("test", TEST),
            ] {
                assert_eq!(
                    kind(action, spec.name).is_some(),
                    (spec.actions & bit) != 0,
                    "mismatch for {action} {}",
                    spec.name
                );
            }
        }
    }
}
