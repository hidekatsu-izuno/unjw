use super::*;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

pub(super) fn write(
    file: &Path,
    manifest: &str,
    args: &[String],
    classes: Option<&mut incremental::Classes>,
    roots: &[&Path],
) -> Result<()> {
    let mut options = SimpleFileOptions::default()
        .last_modified_time(zip::DateTime::from_date_and_time(1980, 1, 1, 0, 0, 2).unwrap());
    let mut compression = CompressionMethod::default();
    let mut include_manifest = true;
    for arg in args {
        match arg.as_str() {
            "-0" | "--no-compress" => {
                compression = CompressionMethod::Stored;
            }
            "-M" | "--no-manifest" => include_manifest = false,
            _ => anyhow::bail!("unsupported jar option {arg}"),
        }
    }
    options = options.compression_method(compression);
    let mut jar = ZipWriter::new(fs::File::create(file)?);
    if include_manifest {
        jar.start_file("META-INF/MANIFEST.MF", options)?;
        for line in manifest.lines() {
            write!(jar, "{line}\r\n")?;
        }
        jar.write_all(b"\r\n")?;
    }
    if let Some(classes) = classes {
        let mut previous = classes.previous.take();
        for (name, bytes) in &classes.entries {
            if let Some(bytes) = bytes {
                jar.start_file(name, options)?;
                jar.write_all(bytes)?;
            } else {
                let source = previous.as_mut().context("missing previous JAR")?;
                let mut entry = source.by_name(name)?;
                if entry.compression() == compression {
                    jar.raw_copy_file(entry)?;
                } else {
                    jar.start_file(name, options)?;
                    std::io::copy(&mut entry, &mut jar)?;
                }
            }
        }
    }
    for root in roots {
        if root.is_dir() {
            let root = root.canonicalize()?;
            add(&mut jar, &root, &root, options, &file.canonicalize()?)?;
        }
    }
    jar.finish()?;
    Ok(())
}

fn add(
    jar: &mut ZipWriter<fs::File>,
    root: &Path,
    dir: &Path,
    options: SimpleFileOptions,
    destination: &Path,
) -> Result<()> {
    let mut entries = fs::read_dir(dir)?.collect::<std::io::Result<Vec<_>>>()?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let kind = entry.file_type()?;
        // An explicit source path can contain the build directory.
        if path == destination {
            continue;
        }
        if kind.is_dir() {
            add(jar, root, &path, options, destination)?;
        } else if kind.is_file() {
            let name = text(path.strip_prefix(root)?)?.replace(std::path::MAIN_SEPARATOR, "/");
            jar.start_file(&name, options)
                .with_context(|| format!("packing {name}"))?;
            std::io::copy(&mut fs::File::open(path)?, jar)?;
        }
    }
    Ok(())
}
