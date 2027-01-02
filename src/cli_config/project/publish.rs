//! Maven publication and Central Portal staging.
mod central;
mod snapshot;
use super::{Dependencies, Scope, Target, builder, component};
use crate::cli_config::{Config, config_path};
use anyhow::{Context, Result, ensure};
use hyper::{Request, header::HeaderValue};
use std::{
    ffi::OsString,
    fmt::Write,
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

const HELP: &str = "Usage: unjw publish (--repository DIR|HTTPS_URL | --central) [--config FILE]
       [--group-id ID] [--artifact-id ID] [--version VERSION]
       [--with-sources] [--with-javadoc] [--offline] [--locked] [--dry-run]
       [--signing-key ID] [--bundle FILE]
       unjw publish --central (--status ID | --release ID | --drop ID)
Coordinates default to project.groupId, project.artifactId (or name) and project.version.
Use UNJW_PUBLISH_TOKEN for HTTPS repositories, CENTRAL_USERNAME and CENTRAL_PASSWORD
for Central user tokens. --central stages signed releases for manual approval and
publishes -SNAPSHOT versions directly. --bundle saves the signed release ZIP.
--dry-run disables uploads. --central-url HTTPS_ORIGIN overrides the Central server.";

pub(super) struct Publication {
    repository: String,
    group: String,
    artifact: String,
    version: String,
    dry_run: bool,
    central: bool,
    signing_key: Option<String>,
    bundle: Option<PathBuf>,
    pom: Option<Pom>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Pom {
    description: String,
    url: String,
    license_name: String,
    license_url: String,
    developer_name: String,
    developer_email: String,
    scm_url: String,
    scm_connection: String,
    scm_developer_connection: String,
}

pub(crate) fn publish(mut args: impl Iterator<Item = OsString>) -> Result<ExitCode, String> {
    let mut file = None;
    let (mut repository, mut group, mut artifact, mut version) = (None, None, None, None);
    let (mut signing_key, mut bundle, mut origin) = (None, None, None);
    let mut operation = None;
    let mut extras = builder::Extras::default();
    let (mut offline, mut locked, mut dry_run, mut central) = (false, false, false, false);
    while let Some(arg) = args.next() {
        if let Some(path) = config_path(&arg, &mut args)? {
            if file.replace(path).is_some() {
                return Err("specify --config only once".into());
            }
            continue;
        }
        let flag = arg.to_str().ok_or("expected a publish option")?;
        let value = |args: &mut dyn Iterator<Item = OsString>| {
            args.next()
                .and_then(|s| s.into_string().ok())
                .filter(|s| !s.is_empty() && !s.starts_with('-'))
                .ok_or_else(|| format!("{flag} requires a value"))
        };
        let field = match flag {
            "--help" | "-h" => return crate::show_help(HELP),
            "--offline" => {
                offline = true;
                continue;
            }
            "--locked" => {
                locked = true;
                continue;
            }
            "--dry-run" => {
                dry_run = true;
                continue;
            }
            "--central" => {
                central = true;
                continue;
            }
            "--with-sources" => {
                extras.sources = true;
                continue;
            }
            "--with-javadoc" => {
                extras.javadoc = true;
                continue;
            }
            "--repository" => &mut repository,
            "--central-url" => &mut origin,
            "--signing-key" => &mut signing_key,
            "--bundle" => &mut bundle,
            "--group-id" => &mut group,
            "--artifact-id" => &mut artifact,
            "--version" => &mut version,
            "--status" | "--release" | "--drop" => {
                if operation
                    .replace((flag.to_owned(), value(&mut args)?))
                    .is_some()
                {
                    return Err("choose one deployment operation".into());
                }
                continue;
            }
            _ => return Err(format!("unexpected argument {flag}\n{HELP}")),
        };
        if field.replace(value(&mut args)?).is_some() {
            return Err(format!("specify {flag} only once"));
        }
    }
    if central == repository.is_some()
        || (!central
            && (origin.is_some()
                || operation.is_some()
                || signing_key.is_some()
                || bundle.is_some()))
    {
        return Err(HELP.into());
    }
    let mut repository = repository
        .or(origin)
        .unwrap_or_else(|| "https://central.sonatype.com".into());
    if repository.starts_with("https://") {
        let url = url::Url::parse(&repository).map_err(|e| e.to_string())?;
        if !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
            || (central && url.path() != "/")
        {
            return Err("expected an HTTPS URL without credentials, query or fragment and a bare origin for Central".into());
        }
        repository = repository.trim_end_matches('/').to_owned();
        if offline && !dry_run {
            return Err("cannot publish to HTTPS offline".into());
        }
    } else if central || repository.contains("://") {
        return Err("repository must be HTTPS or a directory".into());
    }
    if let Some((action, id)) = operation {
        if dry_run
            || locked
            || file.is_some()
            || group.is_some()
            || artifact.is_some()
            || version.is_some()
            || bundle.is_some()
            || signing_key.is_some()
            || extras.sources
            || extras.javadoc
        {
            return Err("deployment operations cannot be combined with build options".into());
        }
        return central::operation(&repository, &action, &id)
            .map(|_| ExitCode::SUCCESS)
            .map_err(|e| format!("{e:#}"));
    }
    let file = file.unwrap_or_else(super::default_config);
    let run = || -> Result<()> {
        let project = Config::parse(&fs::read(&file)?)
            .map_err(anyhow::Error::msg)?
            .project
            .context("missing project")?;
        let group = group
            .or(project.group_id)
            .context("set project.groupId or --group-id")?;
        let artifact = artifact.or(project.artifact_id).unwrap_or(project.name);
        let version = version
            .or(project.version)
            .context("set project.version or --version")?;
        ensure!(
            group.split('.').all(component) && component(&artifact) && component(&version),
            "invalid Maven publication coordinates"
        );
        ensure!(
            !matches!(
                version.as_str(),
                "latest" | "exclude" | "LATEST" | "RELEASE" | "-SNAPSHOT"
            ),
            "invalid Maven publication version"
        );
        if version.ends_with("-SNAPSHOT") {
            ensure!(
                bundle.is_none() && signing_key.is_none(),
                "SNAPSHOT uploads do not use Central release bundles"
            );
            if central {
                repository.push_str("/repository/maven-snapshots");
            }
        } else if central {
            project
                .pom
                .as_ref()
                .context("Central releases require project.pom metadata")?
                .validate()?;
            extras.sources = true;
            extras.javadoc = true;
        }
        extras.publish = Some(Publication {
            repository,
            group,
            artifact,
            version,
            dry_run,
            central,
            signing_key,
            bundle: bundle.map(PathBuf::from),
            pom: project.pom,
        });
        builder::execute(&file, locked, offline, vec![Target::Jar], extras, None)
    };
    run().map_err(|e| format!("{}: {e:#}", file.display()))?;
    Ok(ExitCode::SUCCESS)
}

fn send(mut request: Request<Vec<u8>>, central: bool) -> Result<Option<Vec<u8>>> {
    let auth = if central {
        let user = std::env::var("CENTRAL_USERNAME").context("missing CENTRAL_USERNAME")?;
        let password = std::env::var("CENTRAL_PASSWORD").context("missing CENTRAL_PASSWORD")?;
        ensure!(
            !user.is_empty() && !password.is_empty(),
            "empty Central token"
        );
        let scheme = if request.method() == hyper::Method::POST
            || request.method() == hyper::Method::DELETE
        {
            "Bearer"
        } else {
            "Basic"
        };
        Some(format!(
            "{scheme} {}",
            unjw_crypto::base64::encode_block(format!("{user}:{password}").as_bytes())
        ))
    } else {
        std::env::var("UNJW_PUBLISH_TOKEN")
            .ok()
            .map(|s| format!("Bearer {s}"))
    };
    if let Some(auth) = auth {
        let mut header = HeaderValue::from_str(&auth)?;
        header.set_sensitive(true);
        request.headers_mut().insert("authorization", header);
    }
    crate::runtime_cli::project::transfer(request)
}

impl Publication {
    fn pom(&self, deps: &Dependencies) -> String {
        // Maven components and resolved versions are validated by the resolver.
        let mut xml = format!(
            r#"<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <groupId>{}</groupId>
  <artifactId>{}</artifactId>
  <version>{}</version>
"#,
            self.group, self.artifact, self.version
        );
        if let Some(pom) = &self.pom {
            pom.write(&mut xml, &self.artifact);
        }
        xml.push_str("  <dependencies>\n");
        for (key, dep) in &deps.0 {
            let scope = match dep.scope {
                Scope::Compile => "compile",
                Scope::Provided => "provided",
                Scope::Runtime => "runtime",
                Scope::Test => continue,
            };
            let (group, name) = key.split_once(':').unwrap();
            writeln!(xml,"    <dependency>\n      <groupId>{group}</groupId>\n      <artifactId>{name}</artifactId>\n      <version>{}</version>\n      <scope>{scope}</scope>",dep.version).unwrap();
            if let Some(kind) = &dep.kind {
                writeln!(xml, "      <type>{kind}</type>").unwrap();
            }
            if let Some(c) = &dep.classifier {
                writeln!(xml, "      <classifier>{c}</classifier>").unwrap();
            }
            if !dep.exclusions.is_empty() {
                xml.push_str("      <exclusions>\n");
                let mut rules = dep.exclusions.iter().collect::<Vec<_>>();
                rules.sort();
                for rule in rules {
                    let (g, a) = rule.split_once(':').unwrap();
                    writeln!(xml,"        <exclusion><groupId>{g}</groupId><artifactId>{a}</artifactId></exclusion>").unwrap();
                }
                xml.push_str("      </exclusions>\n");
            }
            xml.push_str("    </dependency>\n");
        }
        xml.push_str("  </dependencies>\n</project>\n");
        xml
    }

    pub(super) fn deploy(
        &self,
        deps: &Dependencies,
        jar: &Path,
        attachments: &[(&str, PathBuf)],
    ) -> Result<()> {
        let dir = format!(
            "{}/{}/{}",
            self.group.replace('.', "/"),
            self.artifact,
            self.version
        );
        let snapshot = if let Some(prefix) = self.version.strip_suffix("-SNAPSHOT") {
            Some(self.snapshot(&dir, prefix)?)
        } else {
            None
        };
        let actual = snapshot.as_ref().map_or(&self.version, |v| &v.value);
        let stem = format!("{}-{}", self.artifact, actual);
        let pom = jar.with_extension("pom");
        fs::write(&pom, self.pom(deps))?;
        let mut files = vec![(format!("{stem}.jar"), jar)];
        for (class, path) in attachments {
            files.push((format!("{stem}-{class}.jar"), path.as_path()));
        }
        files.push((format!("{stem}.pom"), pom.as_path()));
        if let Some(snapshot) = snapshot {
            return self.publish_snapshot(&dir, snapshot, &files);
        }
        if self.central {
            ensure!(
                !deps.0.iter().any(|(_, d)| d.version.ends_with("-SNAPSHOT")),
                "Central releases cannot depend on SNAPSHOT versions"
            );
            return self.stage(&dir, &files);
        }
        let repo = &self.repository;
        if self.dry_run {
            for (name, _) in files {
                println!("Would publish {repo}/{dir}/{name}");
            }
        } else if repo.starts_with("https://") {
            for (name, path) in files {
                let url = format!("{repo}/{dir}/{name}");
                send(
                    Request::put(&url)
                        .header("if-none-match", "*")
                        .body(fs::read(path)?)?,
                    false,
                )
                .with_context(|| format!("uploading {name}"))?;
                println!("Published {url}");
            }
        } else {
            let destination = Path::new(&self.repository).join(dir);
            ensure!(
                !destination.try_exists()?,
                "release already exists: {}",
                destination.display()
            );
            let parent = destination.parent().unwrap();
            fs::create_dir_all(parent)?;
            let stage = tempfile::tempdir_in(parent)?;
            for (name, path) in files {
                fs::copy(path, stage.path().join(name))?;
            }
            fs::rename(stage.path(), &destination)?;
            println!("Published {}", destination.display());
        }
        Ok(())
    }
}
