//! Source module locations use the directory name, not the declaration inside
//! module-info.java. Only the compiler parses that declaration.
use super::*;
use std::collections::BTreeMap;

const PARENT: &str = "MODULE_SOURCE_PATH";

#[derive(Default)]
pub(super) struct Options {
    pattern: Option<Vec<Module>>,
    roots: Option<Vec<String>>,
    named: BTreeMap<String, Vec<String>>,
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: impl Fn(&mut T) -> &Runtime + Copy + Send + Sync + 'static,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ConfigureJavaModuleSources.name(),
        move |mut caller: Caller<'_, T>,
              cache: Rooted<ExternRef>,
              arg: GuestArray,
              paths: GuestArray,
              release: i32,
              array: GuestArray,
              string: ModuleObject,
              location: ModuleObject| {
            let cache = table(&caller, &cache)?;
            let value = text(&mut caller, &arg)?;
            let paths = path_list(&mut caller, Some(paths))?;
            let mut scopes = cache.lock_unpoisoned();
            let scope = scopes.entry(PARENT.into()).or_default();
            if scope
                .source
                .configure(runtime(caller.data_mut()), release, &value, paths)
                .is_err()
            {
                return Ok((-1i32, None::<GuestArray>));
            }
            scope.groups = vec![scope.source.modules()];
            scope.explicit.clear();
            let Some(roots) = &scope.source.roots else {
                return Ok((0, None));
            };
            let templates = Templates::new(&mut caller, arg, &array, &string, &location)?;
            let paths = roots
                .iter()
                .map(|path| templates.string(&mut caller, path))
                .collect::<Result<Vec<_>>>()?;
            Ok((
                0,
                Some(ArrayRef::new_fixed(&mut caller, &templates.array, &paths)?),
            ))
        },
    )?;
    Ok(())
}

impl Options {
    pub(super) fn configure(
        &mut self,
        runtime: &Runtime,
        release: i32,
        value: &str,
        paths: Vec<String>,
    ) -> anyhow::Result<()> {
        if let Some((name, path)) = value.split_once('=').filter(|(name, _)| {
            !name.is_empty()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"$._".contains(&b))
        }) {
            anyhow::ensure!(
                !self.named.contains_key(name),
                "duplicate module source path"
            );
            let paths: Vec<_> = path.split_terminator(':').map(str::to_owned).collect();
            for path in &paths {
                anyhow::ensure!(
                    directory(runtime, path, release)?,
                    "invalid module source directory"
                );
            }
            self.named.insert(name.into(), paths);
        } else {
            anyhow::ensure!(self.pattern.is_none(), "duplicate module source pattern");
            let expanded = expand(paths)?;
            let mut roots = Some(Vec::new());
            let mut patterns = Vec::new();
            for path in &expanded {
                let (prefix, suffix) = if let Some((prefix, suffix)) = path.split_once('*') {
                    anyhow::ensure!(
                        prefix.ends_with('/')
                            && !suffix.contains('*')
                            && (suffix.is_empty() || suffix.starts_with('/')),
                        "invalid module marker"
                    );
                    (
                        prefix.strip_suffix('/').unwrap(),
                        suffix.strip_prefix('/').unwrap_or(""),
                    )
                } else {
                    (path.as_str(), "")
                };
                if !suffix.is_empty() {
                    roots = None;
                } else if let Some(roots) = &mut roots {
                    roots.push(prefix.to_owned());
                }
                patterns.push((prefix, suffix));
            }
            self.pattern = Some(discover(runtime, patterns, release)?);
            self.roots = roots;
        }
        Ok(())
    }

    pub(super) fn modules(&self) -> Vec<Module> {
        let mut result = Vec::new();
        for module in self.pattern.iter().flatten() {
            if !self.named.contains_key(&module.name) {
                result.push(Module::new(
                    module.display.clone(),
                    module.name.clone(),
                    module.paths.clone(),
                ));
            }
        }
        for (name, paths) in &self.named {
            result.push(Module::new(
                format!("{PARENT}[{name}]"),
                name.clone(),
                paths.clone(),
            ));
        }
        result
    }
}

// Expand nested brace alternatives iteratively so input depth cannot overflow
// the host stack. Bound the expanded path data independently of guest memory.
fn expand(mut pending: Vec<String>) -> anyhow::Result<Vec<String>> {
    pending.reverse();
    let mut out = Vec::new();
    let mut bytes = 0usize;
    while let Some(path) = pending.pop() {
        let Some(start) = path.find('{') else {
            anyhow::ensure!(!path.contains('}'), "unmatched closing brace");
            out.push(path);
            continue;
        };
        let mut depth = 0;
        let mut parts = Vec::new();
        let mut previous = start + 1;
        let mut suffix = None;
        for (index, ch) in path.bytes().enumerate().skip(start + 1) {
            match ch {
                b'{' => depth += 1,
                b'}' if depth > 0 => depth -= 1,
                b',' | b'}' if depth == 0 => {
                    parts.push(&path[previous..index]);
                    previous = index + 1;
                    if ch == b'}' {
                        suffix = Some(&path[previous..]);
                        break;
                    }
                }
                _ => {}
            }
        }
        let suffix = suffix.ok_or_else(|| anyhow::anyhow!("unmatched opening brace"))?;
        for part in parts.into_iter().rev() {
            bytes += start + part.len() + suffix.len();
            anyhow::ensure!(
                bytes <= 16 * 1024 * 1024 && pending.len() + out.len() < 65536,
                "module path too large"
            );
            pending.push(format!("{}{part}{suffix}", &path[..start]));
        }
    }
    Ok(out)
}

pub(super) fn discover<'a>(
    runtime: &Runtime,
    roots: impl IntoIterator<Item = (&'a str, &'a str)>,
    release: i32,
) -> anyhow::Result<Vec<Module>> {
    let mut modules = BTreeMap::<String, (Vec<String>, bool)>::new();
    for (prefix, suffix) in roots {
        if !directory(runtime, prefix, release)? {
            continue;
        }
        for child in directory_children(runtime, prefix, release)? {
            let name = file_name(&child).to_owned();
            let path = if suffix.is_empty() {
                child
            } else {
                join(&child, suffix)
            };
            if directory(runtime, &path, release)? {
                let (paths, has_info) = modules.entry(name).or_default();
                *has_info |=
                    runtime.compiler_file_type(&join(&path, "module-info.java"), release).is_ok();
                paths.push(path);
            }
        }
    }
    Ok(modules
        .into_iter()
        .filter(|(_, (_, present))| *present)
        .map(|(name, (paths, _))| Module::new(format!("{PARENT}[{name}]"), name, paths))
        .collect())
}
