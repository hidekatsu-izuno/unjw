//! Documentation generation uses the same Java tokenizer, header parser and
//! capability-checked paths as the compiler. No host doclet or JDK process.
use super::*;
use unjw::java::compiler::{
    syntax::{UnitDeclaration, parse_unit_headers},
    tokenize,
};

fn arity(option: &str, release: i32) -> i32 {
    match option {
        "-classpath" | "-cp" | "-sourcepath" | "-encoding" | "-source" | "-Xmaxerrs"
        | "-Xmaxwarns" | "-bootclasspath" | "-extdirs" | "-doclet" | "-docletpath"
        | "-subpackages" | "-exclude" | "-locale" => 1,
        "--class-path"
        | "--source-path"
        | "--module-source-path"
        | "--upgrade-module-path"
        | "--system"
        | "--module-path"
        | "-p"
        | "--add-modules"
        | "--limit-modules"
        | "--module"
        | "--release"
        | "--source"
        | "--add-reads"
        | "--add-exports"
        | "--patch-module"
        | "--add-opens"
        | "--show-members"
        | "--show-types"
        | "--show-packages"
        | "--show-module-contents"
        | "--expand-requires"
            if release >= 9 =>
        {
            1
        }
        "-quiet" | "-verbose" | "-public" | "-protected" | "-private" | "-package" | "-Xwerror"
        | "-Werror" | "-breakiterator" | "-Xclasses" | "-help" | "-X" => 0,
        "--help" | "--help-extra" | "--version" | "--ignore-source-errors" if release >= 9 => 0,
        "--disable-line-doc-comments" if release >= 23 => 0,
        "--enable-preview" if release >= 12 => 0,
        _ => -1,
    }
}
pub fn link<T: 'static>(
    l: &mut Linker<T>,
    runtime: impl Fn(&mut T) -> &Runtime + Copy + Send + Sync + 'static,
) -> Result<()> {
    l.func_wrap(
        MODULE,
        Import::JavadocOption.name(),
        |mut c: Caller<'_, T>, arg: GuestArray, release: i32| {
            Ok(arity(
                &String::from_utf16_lossy(&units(&mut c, &arg)?),
                release,
            ))
        },
    )?;
    l.func_wrap(
        MODULE,
        Import::JavadocTask.name(),
        move |mut c: Caller<'_, T>, args: GuestArray, entries: GuestArray, release: i32| {
            let options = guest_strings(&mut c, &args)?
                .iter()
                .map(|s| String::from_utf16_lossy(s))
                .collect::<Vec<_>>();
            let source = guest_strings(&mut c, &entries)?;
            let files = source.chunks_exact(3).map(|s| s[1].clone()).collect();
            Ok(i32::from(
                generate(
                    runtime(c.data_mut()),
                    java_version(release)?,
                    &options,
                    files,
                )
                .is_ok(),
            ))
        },
    )?;
    l.func_wrap(
        MODULE,
        Import::RunJavadoc.name(),
        move |mut c: Caller<'_, T>, args: GuestArray, release: i32, chars: GuestArray| {
            let entries = unjw_host_wasmtime::object::rooted_elems(&args, &mut c)?;
            let mut options = Vec::new();
            for arg in entries {
                let text = arg
                    .unwrap_anyref()
                    .context("missing documentation option")?
                    .unwrap_rooted_array(&mut c)?;
                options.push(String::from_utf16_lossy(&units(&mut c, &text)?));
            }
            match generate(
                runtime(c.data_mut()),
                java_version(release)?,
                &options,
                Vec::new(),
            ) {
                Ok(()) => Ok((0, None)),
                Err(error) => Ok((1, Some(char_array(&mut c, &chars, error.encode_utf16())?))),
            }
        },
    )?;
    Ok(())
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub(super) fn generate(
    runtime: &Runtime,
    version: JavaVersion,
    args: &[String],
    mut files: Vec<Vec<u16>>,
) -> std::result::Result<(), String> {
    let release = i32::from(version.release());
    let mut destination = ".";
    let mut options = args.iter();
    while let Some(arg) = options.next() {
        match arg.as_str() {
            "-d" => destination = options.next().ok_or("missing output directory")?,
            "-quiet" | "-notimestamp" | "-noindex" | "-nonavbar" | "-nohelp" | "-notree"
            | "-Xdoclint:none" | "-public" | "-protected" | "-private" | "-package" => {}
            "-encoding" | "-docencoding" | "-charset"
                if options
                    .next()
                    .is_some_and(|s| s.eq_ignore_ascii_case("UTF-8")) => {}
            s if s.ends_with(".java") && !s.starts_with('-') => {
                let bytes = runtime.read_bytes(&s.encode_utf16().collect::<Vec<_>>(), release)
                    .map_err(|_| format!("cannot read {s}"))?;
                files.push(
                    std::str::from_utf8(&bytes)
                        .map_err(|_| "invalid source encoding")?
                        .encode_utf16()
                        .collect(),
                );
            }
            _ => return Err(format!("unsupported documentation option {arg}")),
        }
    }
    let mut pages = Vec::new();
    let mut index = String::from("<!doctype html><meta charset=utf-8><title>API</title><ul>");
    for source in files {
        let tree = parse_unit_headers(&tokenize(&source, version)).map_err(|_| "invalid source")?;
        let UnitDeclaration::Ordinary { package, types } = tree.declaration else {
            return Err("expected ordinary source".into());
        };
        let package = package
            .map(|p| {
                p.name
                    .into_iter()
                    .map(|n| n.text)
                    .collect::<Vec<_>>()
                    .join(".")
            })
            .unwrap_or_default();
        for ty in types {
            let name = ty.name.text;
            let qualified = if package.is_empty() {
                name.clone()
            } else {
                format!("{package}.{name}")
            };
            let path = format!("{}.html", qualified.replace('.', "/"));
            let before = String::from_utf16_lossy(&source[..ty.span.start]);
            let doc = before
                .trim_end()
                .strip_suffix("*/")
                .and_then(|s| s.rsplit_once("/**"))
                .map(|(_, comment)| comment.trim())
                .filter(|s| !s.contains("*/"))
                .unwrap_or("");
            let title = escape(&qualified);
            let page = format!(
                "<!doctype html><meta charset=utf-8><title>{title}</title><h1>{title}</h1><p>{}</p>",
                escape(doc)
            );
            index.push_str(&format!(
                "<li><a href=\"{}\">{title}</a></li>",
                escape(&path)
            ));
            pages.push((path, page));
        }
    }
    if pages.is_empty() {
        return Err("no documentable types".into());
    }
    index.push_str("</ul>");
    pages.push(("index.html".into(), index));
    for (name, html) in pages {
        let path = format!("{destination}/{name}");
        runtime.write_compiler_output(&path, release, html.into_bytes())
            .map_err(|_| format!("cannot write {path}"))?;
    }
    Ok(())
}
