//! Selects the document root compiled into a binary Servlet deployment.

use std::io::{Read, Seek};

use std::sync::Arc;

use anyhow::Result;

use crate::{
    java::binary_archive::{BinaryArchive, resource_bytes},
    wasm::archive_runtime::web::{File, Resources, WEB_RESOURCES, extension},
};

use super::fragments::{Libraries, web_resource_path};

pub(super) fn collect<R: Read + Seek>(
    archive: &mut BinaryArchive<R>,
    libraries: &Libraries,
    mime_types: Vec<(String, String)>,
    mut welcome: Vec<String>,
    is_jsp: impl Fn(&str) -> bool,
) -> Result<Resources> {
    if welcome.is_empty() {
        welcome = ["index.html", "index.htm", "index.jsp"]
            .map(str::to_owned)
            .to_vec();
    } else {
        for name in &mut welcome {
            let mut segments = Vec::new();
            for segment in name.split('/') {
                match segment {
                    "." => {}
                    ".." => {
                        segments.pop();
                    }
                    _ => segments.push(segment),
                }
            }
            *name = segments.join("/");
        }
    }
    let mut web = Resources {
        target: crate::java::JavaVersion::from_release(archive.target_release()).unwrap(),
        welcome,
        mime_types,
        ..Resources::default()
    };
    web.directories.insert("/".to_owned());
    let mut files = Vec::new();
    for path in archive.root_names() {
        let path = path?;
        if let Some(dir) = path.strip_suffix('/') {
            if web_resource_path(dir) {
                add_directory(&mut web, &format!("/{dir}"), None);
            }
        } else if web_resource_path(&path) {
            files.push(format!("/{path}"));
        }
    }
    files.sort_unstable();
    for path in files {
        if available(&mut web, &path) {
            let (bytes, modified) = archive.read_member_with_modified(0, &path[1..])?;
            let bytes = resource_bytes(&path, bytes, &archive.bundles)?;
            let static_file = statically_served(&path) && !is_jsp(&path);
            add_file(&mut web, path, bytes, static_file, modified, None);
        }
    }
    for library in libraries.classpath() {
        let origin = Arc::<str>::from(library.path.as_str());
        for path in &library.archive.directories {
            if let Some(path) = path
                .strip_prefix(WEB_RESOURCES)
                .filter(|path| web_resource_path(path))
            {
                add_directory(&mut web, &format!("/{path}"), Some(&origin));
            }
        }
        for resource in &library.archive.resources {
            if let Some(path) = resource
                .path
                .strip_prefix(WEB_RESOURCES)
                .filter(|path| web_resource_path(path))
            {
                let path = format!("/{path}");
                if available(&mut web, &path) {
                    let static_file = statically_served(&path) && !is_jsp(&path);
                    add_file(
                        &mut web,
                        path,
                        resource_bytes(&resource.path, resource.bytes.clone(), &archive.bundles)?,
                        static_file,
                        resource.modified,
                        Some(&origin),
                    );
                }
            }
        }
    }
    Ok(web)
}

fn statically_served(path: &str) -> bool {
    let suffix = extension(path).to_ascii_lowercase();
    !matches!(
        suffix.as_str(),
        "class" | "java" | "jsp" | "jspx" | "jspf" | "tag" | "tagx"
    ) && !path.starts_with("/WEB-INF/lib/")
        && !path.starts_with("/WEB-INF/lib-provided/")
}

fn ancestors(path: &str) -> impl Iterator<Item = &str> {
    path.rmatch_indices('/')
        .filter(|(index, _)| *index != 0)
        .map(|(index, _)| &path[..index])
}

fn available(web: &mut Resources, path: &str) -> bool {
    if web.directories.contains(path) {
        web.collisions.insert(path.to_owned());
        return false;
    }
    !web.files.contains_key(path)
}

fn record_directory(web: &mut Resources, path: &str, origin: Option<&Arc<str>>) {
    let first = if web.files.contains_key(path) {
        // A file in an earlier root wins at this exact path only. Children
        // in a later root remain independently addressable.
        web.collisions.insert(path.to_owned())
    } else {
        web.directories.insert(path.to_owned())
    };
    if first && let Some(origin) = origin {
        web.origins.insert(format!("{path}/"), origin.clone());
    }
}

fn add_directory(web: &mut Resources, path: &str, origin: Option<&Arc<str>>) {
    for parent in ancestors(path) {
        record_directory(web, parent, origin);
    }
    record_directory(web, path, origin);
}

fn add_file(
    web: &mut Resources,
    path: String,
    bytes: Vec<u8>,
    static_file: bool,
    modified: Option<i64>,
    origin: Option<&Arc<str>>,
) {
    let content_type = web.mime_type(&path).to_owned();
    for parent in ancestors(&path) {
        record_directory(web, parent, origin);
    }
    if let Some(origin) = origin {
        web.origins.insert(path.clone(), origin.clone());
    }
    web.files.insert(
        path,
        File {
            packed: None,
            content_type,
            bytes,
            static_file,
            modified,
        },
    );
}
