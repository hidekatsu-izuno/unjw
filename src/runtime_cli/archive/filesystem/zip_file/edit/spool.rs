//! Buffered seekable ZipFS writes. An anonymous scratch file stays within
//! the mount capability and is released when its last reader goes away.
use super::*;
use std::io::Write;

const MEMORY_LIMIT: usize = 10 * 1024 * 1024;
const BLOCK: usize = 64 * 1024;

pub(super) struct Spool {
    location: Location,
    memory: Vec<u8>,
    file: Option<File>,
    len: usize,
}

pub(super) fn scratch(location: &Location) -> Result<File> {
    let mut random = [0; 16];
    crate::runtime_cli::entropy::rand_bytes(&mut random)?;
    in_tokio(async {
        let mut fs = Filesystem::default();
        let (dir, path) = fs.location(location.clone())?;
        let parent = path.rfind('/').map_or("", |i| &path[..=i]);
        let name = format!("{parent}.unjw-{:032x}.tmp", u128::from_ne_bytes(random));
        let mut view = fs.view();
        let fd = view
            .open_at(
                copy(&dir),
                PathFlags::empty(),
                name.clone(),
                OpenFlags::CREATE | OpenFlags::EXCLUSIVE,
                DescriptorFlags::READ | DescriptorFlags::WRITE,
            )
            .await
            .map_err(|e| wasmtime::format_err!("{e}"))?;
        // Remove the name before writing any guest bytes. Never fall back
        // to the host temporary directory when the mount denies an operation.
        view.unlink_file_at(dir, name)
            .await
            .map_err(|e| wasmtime::format_err!("{e}"))?;
        let Descriptor::File(file) = view.table.delete(fd)? else {
            wasmtime::bail!("not a scratch file");
        };
        Ok(file.file.try_clone()?)
    })
}

impl Spool {
    pub(super) fn new(location: Location, force: bool) -> Result<Self> {
        let file = if force {
            Some(scratch(&location)?)
        } else {
            None
        };
        Ok(Self {
            location,
            memory: Vec::new(),
            file,
            len: 0,
        })
    }

    pub(super) fn len(&self) -> usize {
        self.len
    }

    fn prepare(&mut self, end: usize) -> Result<()> {
        wasmtime::ensure!(end <= i32::MAX as usize, "ZipFS entry too large");
        if self.file.is_none() && end > MEMORY_LIMIT {
            let mut file = scratch(&self.location)?;
            file.write_all(&self.memory)?;
            self.memory = Vec::new();
            self.file = Some(file);
        } else if self.file.is_none() && end > self.memory.capacity() {
            let target = end.max(
                self.memory
                    .capacity()
                    .saturating_mul(2)
                    .clamp(8, MEMORY_LIMIT),
            );
            self.memory.try_reserve_exact(target - self.memory.len())?;
        }
        Ok(())
    }

    pub(super) fn append_from(&mut self, mut input: impl Read) -> Result<()> {
        let mut buf = vec![0; BLOCK];
        loop {
            let n = input.read(&mut buf)?;
            if n == 0 {
                return Ok(());
            }
            self.prepare(self.len + n)?;
            if let Some(file) = &mut self.file {
                file.write_all(&buf[..n])?;
            } else {
                self.memory.extend_from_slice(&buf[..n]);
            }
            self.len += n;
        }
    }

    pub(super) fn transfer<T: 'static>(
        &mut self,
        caller: &mut Caller<'_, T>,
        endpoint: &crate::runtime_cli::archive::filesystem::channel::BufferEndpoint,
        offset: usize,
        pos: usize,
        n: usize,
        read: bool,
    ) -> Result<()> {
        let end = pos.checked_add(n).context("invalid ZipFS buffer range")?;
        if !read {
            self.prepare(end)?;
        }
        if let Some(file) = &mut self.file {
            file.seek(SeekFrom::Start(pos as u64))?;
            // The memory backing is no longer needed after spilling.
            // Reuse it for subsequent transfers, including single-byte writes.
            if self.memory.len() < n.min(BLOCK) {
                self.memory.resize(n.min(BLOCK), 0);
            }
            let mut done = 0;
            while done < n {
                let part = &mut self.memory[..(n - done).min(BLOCK)];
                if read {
                    file.read_exact(part)?;
                    wasmtime::ensure!(
                        endpoint.write(caller, offset + done, part)?,
                        "guest buffer write"
                    );
                } else {
                    wasmtime::ensure!(
                        endpoint.read(caller, offset + done, part)?,
                        "guest buffer read"
                    );
                    file.write_all(part)?;
                }
                done += part.len();
            }
        } else if read {
            wasmtime::ensure!(
                endpoint.write(caller, offset, &self.memory[pos..end])?,
                "guest buffer write"
            );
        } else {
            if end > self.len {
                self.memory.resize(end, 0);
            }
            wasmtime::ensure!(
                endpoint.read(caller, offset, &mut self.memory[pos..end])?,
                "guest buffer read"
            );
        }
        self.len = self.len.max(end);
        Ok(())
    }

    pub(super) fn seal(
        self,
        options: SimpleFileOptions,
        raw: &[u8],
        encoding: Encoding,
    ) -> Result<Arc<Archive>> {
        if let Some(mut file) = self.file {
            file.rewind()?;
            let mut writer = ZipWriter::new(scratch(&self.location)?);
            writer.start_file_with_options(options.name(raw))?;
            io::copy(&mut file.take(self.len as u64), &mut writer)?;
            let mut archive = writer.finish()?;
            if encoded::ambiguous(raw, encoding) {
                encoded::clear_file_efs(&mut archive)?;
            }
            let len = archive.metadata()?.len();
            return output::from_storage(Backing::File(Arc::new(archive)), len, encoding);
        }
        let mut writer = ZipWriter::new(io::Cursor::new(Vec::new()));
        writer.start_file_with_options(options.name(raw))?;
        writer.write_all(&self.memory[..self.len])?;
        output::staged(writer.finish()?.into_inner(), encoding, raw)
    }
}
