//! Checked native memory addresses belonging to a Java Wasmtime store.

pub(super) mod mapping;
mod perf_data;

use std::{cell::RefCell, collections::BTreeMap, ops::Range};

use wasmtime::{Result, ensure, error::Context};
use wasmtime_wasi::filesystem::File as WasiFile;

use super::http_host::HostState;
use mapping::{Mapping, PAGE_SIZE};
use perf_data::CounterName;

pub(super) const CORE_MODULE: &str = "unjw:runtime/native-memory";
pub(super) const COMPONENT_INTERFACE: &str = "unjw:runtime/native-memory@0.1.0";
pub(super) const MAPPED_MODULE: &str = "unjw:runtime/mapped-memory";
pub(super) const MAPPED_INTERFACE: &str = "unjw:runtime/mapped-memory@0.1.0";
pub(super) const METRICS_MODULE: &str = "unjw:runtime/system-metrics";
pub(super) const METRICS_INTERFACE: &str = "unjw:runtime/system-metrics@0.1.0";
pub(super) const FILE_MAPPING_INTERFACE: &str = "unjw:runtime/file-mapping@0.1.0";
pub(super) const PERF_MODULE: &str = "unjw:runtime/perf-data";
pub(super) const PERF_INTERFACE: &str = "unjw:runtime/perf-data@0.1.0";

#[derive(Default)]
pub(super) struct Memory {
    blocks: BTreeMap<i64, Region>,
    last_end: i64,
    perf_data: perf_data::PerfData,
}

enum Region {
    Allocation(RefCell<Vec<u8>>),
    Performance(RefCell<Vec<u8>>),
    Mapped(Mapping),
}

impl Region {
    fn bytes(&self) -> Option<&RefCell<Vec<u8>>> {
        match self {
            Self::Allocation(bytes) | Self::Performance(bytes) => Some(bytes),
            Self::Mapped(_) => None,
        }
    }

    fn len(&self) -> usize {
        match self {
            Self::Allocation(bytes) | Self::Performance(bytes) => bytes.borrow().len(),
            Self::Mapped(mapping) => mapping.length,
        }
    }

    fn read(&self, range: Range<usize>, dst: &mut [u8]) -> Result<()> {
        match self {
            Self::Allocation(bytes) | Self::Performance(bytes) => {
                dst.copy_from_slice(&bytes.borrow()[range])
            }
            Self::Mapped(mapping) => mapping.read(range.start, dst)?,
        }
        Ok(())
    }

    fn write(&self, range: Range<usize>, src: &[u8]) -> Result<()> {
        match self {
            Self::Allocation(bytes) | Self::Performance(bytes) => {
                bytes.borrow_mut()[range].copy_from_slice(src)
            }
            Self::Mapped(mapping) => mapping.write(range.start, src)?,
        }
        Ok(())
    }
}

impl Memory {
    pub(super) fn c_string(&self, address: i64, limit: usize) -> std::result::Result<Vec<u8>, i32> {
        const EFAULT: i32 = 14;
        const ENAMETOOLONG: i32 = 36;
        let (block, range) = self.region(address, 1).map_err(|_| EFAULT)?;
        let available = block.len() - range.start;
        let length = available.min(limit);
        self.with_bytes(address, length as i64, |bytes| {
            Ok(bytes
                .iter()
                .position(|&byte| byte == 0)
                .map(|end| bytes[..end].to_vec()))
        })
        .map_err(|_| EFAULT)?
        .ok_or(if available >= limit {
            ENAMETOOLONG
        } else {
            EFAULT
        })
    }

    pub(super) fn with_bytes<T>(
        &self,
        address: i64,
        length: i64,
        read: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        if length == 0 {
            return read(&[]);
        }
        let (region, range) = self.region(address, length)?;
        match region {
            Region::Allocation(bytes) | Region::Performance(bytes) => read(&bytes.borrow()[range]),
            Region::Mapped(mapping) => {
                let mut bytes = zeroed(range.len()).context("native read allocation failed")?;
                mapping.read(range.start, &mut bytes)?;
                read(&bytes)
            }
        }
    }

    pub(super) fn check_write(&self, address: i64, length: i64) -> Result<()> {
        if length != 0 {
            let (region, _) = self.region(address, length)?;
            if let Region::Mapped(mapping) = region {
                ensure!(mapping.writable(), "read-only file mapping");
            }
        }
        Ok(())
    }

    pub(super) fn write_bytes(&self, address: i64, bytes: &[u8]) -> Result<()> {
        if !bytes.is_empty() {
            let (region, range) = self.region(address, bytes.len() as i64)?;
            region.write(range, bytes)?;
        }
        Ok(())
    }

    pub(super) fn with_chunks(
        &self,
        address: i64,
        length: i64,
        mut visit: impl FnMut(&[u8]),
    ) -> Result<()> {
        if length == 0 {
            return Ok(());
        }
        let (region, range) = self.region(address, length)?;
        match region {
            Region::Allocation(bytes) | Region::Performance(bytes) => visit(&bytes.borrow()[range]),
            Region::Mapped(mapping) => {
                let mut buffer = [0; PAGE_SIZE];
                for start in (range.start..range.end).step_by(buffer.len()) {
                    let count = buffer.len().min(range.end - start);
                    let chunk = &mut buffer[..count];
                    mapping.read(start, chunk)?;
                    visit(chunk);
                }
            }
        }
        Ok(())
    }

    fn next_address(&self, bytes: i64, alignment: i64) -> Option<(i64, i64)> {
        // Reserve zero for null and leave space between blocks. An address that
        // is released or moved by reallocation is never reassigned in this store.
        let base = self.last_end.checked_add(alignment + 7)? & !(alignment - 1);
        Some((base, base.checked_add(bytes)?))
    }

    pub(super) fn allocate(&mut self, bytes: i64) -> i64 {
        self.allocate_region(bytes, Region::Allocation)
    }

    fn allocate_region(&mut self, bytes: i64, region: fn(RefCell<Vec<u8>>) -> Region) -> i64 {
        let Some((base, end)) = self.next_address(bytes, 8) else {
            return 0;
        };
        let Some(block) = usize::try_from(bytes).ok().and_then(zeroed) else {
            return 0;
        };
        self.blocks.insert(base, region(RefCell::new(block)));
        self.last_end = end;
        base
    }

    fn reallocate(&mut self, address: i64, bytes: i64) -> Result<i64> {
        let Some((base, end)) = self.next_address(bytes, 8) else {
            return Ok(0);
        };
        let Ok(size) = usize::try_from(bytes) else {
            return Ok(0);
        };
        let Some(Region::Allocation(block)) = self.blocks.get_mut(&address) else {
            wasmtime::bail!("invalid native memory allocation");
        };
        let block = block.get_mut();
        if size == 0 {
            self.blocks.remove(&address);
            return Ok(0);
        }
        if size <= block.len() {
            block.truncate(size);
            return Ok(address);
        }
        if block.try_reserve_exact(size - block.len()).is_err() {
            return Ok(0);
        }
        block.resize(size, 0);
        let block = self.blocks.remove(&address).unwrap();
        self.blocks.insert(base, block);
        self.last_end = end;
        Ok(base)
    }

    fn release(&mut self, address: i64) -> Result<()> {
        if address != 0 {
            ensure!(
                matches!(self.blocks.get(&address), Some(Region::Allocation(_))),
                "invalid native memory allocation"
            );
            self.blocks.remove(&address);
        }
        Ok(())
    }

    fn region(&self, address: i64, bytes: i64) -> Result<(&Region, Range<usize>)> {
        let (&base, block) = self
            .blocks
            .range(..=address)
            .next_back()
            .context("invalid native memory address")?;
        let offset = usize::try_from(address - base)?;
        let bytes = usize::try_from(bytes)?;
        let end = offset
            .checked_add(bytes)
            .context("native memory range overflow")?;
        ensure!(end <= block.len(), "native memory range out of bounds");
        Ok((block, offset..end))
    }

    fn read(&self, address: i64, width: i32) -> Result<i64> {
        let width = scalar_width(width)?;
        let (block, range) = self.region(address, width as i64)?;
        let mut bits = [0; 8];
        block.read(range, &mut bits[..width])?;
        Ok(i64::from_le_bytes(bits))
    }

    fn write(&self, address: i64, width: i32, bits: i64) -> Result<()> {
        let width = scalar_width(width)?;
        let (block, range) = self.region(address, width as i64)?;
        block.write(range, &bits.to_le_bytes()[..width])?;
        Ok(())
    }

    fn load_average(&self, address: i64, requested: i32) -> Result<i32> {
        ensure!(
            (0..=3).contains(&requested),
            "invalid load average sample count"
        );
        let mut sample = [0.0; 3];
        let received = read_load_average(&mut sample, requested);
        if received > 0 {
            let mut bytes = [0; 3 * 8];
            for (value, target) in sample.iter().zip(bytes.chunks_exact_mut(8)) {
                target.copy_from_slice(&value.to_le_bytes());
            }
            self.write_bytes(address, &bytes[..received as usize * 8])?;
        }
        Ok(received)
    }

    fn fill(&self, address: i64, bytes: i64, value: i32) -> Result<()> {
        if bytes == 0 {
            return Ok(());
        }
        let (block, range) = self.region(address, bytes)?;
        match block {
            Region::Allocation(bytes) | Region::Performance(bytes) => {
                bytes.borrow_mut()[range].fill(value as u8)
            }
            Region::Mapped(mapping) => {
                let buffer = [value as u8; PAGE_SIZE];
                for start in (range.start..range.end).step_by(buffer.len()) {
                    let size = buffer.len().min(range.end - start);
                    mapping.write(start, &buffer[..size])?;
                }
            }
        }
        Ok(())
    }

    fn copy(&self, source: i64, target: i64, bytes: i64, width: i32) -> Result<()> {
        let width = scalar_width(width)?;
        ensure!(
            bytes % width as i64 == 0,
            "incomplete native memory element"
        );
        if bytes == 0 {
            return Ok(());
        }
        let (source, input) = self.region(source, bytes)?;
        let (target, output) = self.region(target, bytes)?;
        let same = std::ptr::eq(source, target);
        if let (Some(source), Some(target)) = (source.bytes(), target.bytes()) {
            let mut data = target.borrow_mut();
            if same {
                data.copy_within(input, output.start);
            } else {
                data[output.clone()].copy_from_slice(&source.borrow()[input]);
            }
            swap_elements(&mut data[output], width);
            return Ok(());
        }
        if let Region::Mapped(mapping) = target {
            ensure!(mapping.writable(), "read-only file mapping");
        }
        let mut buffer = [0; PAGE_SIZE];
        let size = input.len();
        let backwards = same && output.start > input.start;
        for copied in (0..size).step_by(buffer.len()) {
            let count = buffer.len().min(size - copied);
            let i = if backwards {
                size - copied - count
            } else {
                copied
            };
            let chunk = &mut buffer[..count];
            source.read(input.start + i..input.start + i + count, chunk)?;
            swap_elements(chunk, width);
            target.write(output.start + i..output.start + i + count, chunk)?;
        }
        Ok(())
    }

    pub(super) fn map(
        &mut self,
        file: WasiFile,
        mode: i32,
        position: i64,
        length: i64,
        sync: bool,
    ) -> i64 {
        if sync {
            return -1;
        }
        let Ok(mapping) = Mapping::new(file, mode, position, length) else {
            return -1;
        };
        self.insert_mapping(mapping)
    }

    fn insert_mapping(&mut self, mapping: Mapping) -> i64 {
        let Some((base, end)) = self.next_address(mapping.length as i64, PAGE_SIZE as i64) else {
            return -1;
        };
        self.blocks.insert(base, Region::Mapped(mapping));
        self.last_end = end;
        base
    }

    fn unmap(&mut self, address: i64, length: i64) -> i32 {
        if matches!(self.blocks.get(&address), Some(Region::Mapped(m)) if m.length as i64 == length)
        {
            self.blocks.remove(&address);
            0
        } else {
            -1
        }
    }

    fn mapped(&self, address: i64, length: i64) -> Result<(&Mapping, Range<usize>)> {
        let (region, range) = self.region(address, length)?;
        match region {
            Region::Mapped(mapping) if range.start.is_multiple_of(PAGE_SIZE) => {
                Ok((mapping, range))
            }
            _ => wasmtime::bail!("invalid file mapping"),
        }
    }

    fn mapped_is_loaded(&self, address: i64, length: i64) -> i32 {
        self.mapped(address, length)
            .and_then(|(mapping, range)| Ok(i32::from(mapping.is_loaded(range)?)))
            .unwrap_or(-1)
    }

    fn mapped_load(&self, address: i64, length: i64) -> i32 {
        self.mapped(address, length)
            .and_then(|(mapping, range)| Ok(mapping.load(range)?))
            .map_or(-1, |()| 0)
    }

    fn mapped_unload(&self, address: i64, length: i64) -> i32 {
        self.mapped(address, length)
            .and_then(|(mapping, range)| Ok(mapping.unload(range)?))
            .map_or(-1, |()| 0)
    }

    fn mapped_force(&self, address: i64, length: i64) -> i32 {
        self.mapped(address, length)
            .and_then(|(mapping, _)| Ok(mapping.force()?))
            .map_or(-1, |()| 0)
    }
}

fn swap_elements(bytes: &mut [u8], width: usize) {
    if width != 1 {
        for element in bytes.chunks_exact_mut(width) {
            element.reverse();
        }
    }
}

pub(super) fn zeroed(bytes: usize) -> Option<Vec<u8>> {
    if bytes == 0 {
        return None;
    }
    // Keep zeroed allocation fallible without eagerly writing every page.
    bytemuck::try_zeroed_vec(bytes).ok()
}

fn scalar_width(width: i32) -> Result<usize> {
    ensure!(
        matches!(width, 1 | 2 | 4 | 8),
        "invalid native memory width"
    );
    Ok(width as usize)
}

pub(super) fn read_load_average(sample: &mut [f64; 3], requested: i32) -> i32 {
    if !(0..=sample.len() as i32).contains(&requested) {
        return -1;
    }
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        // glibc obtains all three samples from sysinfo. Other libcs can
        // differ in precision, so retain their own getloadavg below.
        let Ok(info) = nix::sys::sysinfo::sysinfo() else {
            return -1;
        };
        let (one, five, fifteen) = info.load_average();
        let n = requested as usize;
        sample[..n].copy_from_slice(&[one, five, fifteen][..n]);
        requested
    }
    #[cfg(any(
        all(target_os = "linux", not(target_env = "gnu")),
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "illumos",
        target_os = "solaris"
    ))]
    {
        // SAFETY: The checked count fits the exclusively borrowed output array.
        unsafe { libc::getloadavg(sample.as_mut_ptr(), requested) }
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "illumos",
        target_os = "solaris"
    )))]
    {
        let _ = (sample, requested);
        -1
    }
}

fn process_identity(kind: i32) -> i64 {
    #[cfg(unix)]
    {
        use rustix::process;
        let id = match kind {
            0 => process::getuid().as_raw(),
            1 => process::geteuid().as_raw(),
            2 => process::getgid().as_raw(),
            3 => process::getegid().as_raw(),
            _ => return -1,
        };
        i64::from(id)
    }
    #[cfg(not(unix))]
    {
        let _ = kind;
        -1
    }
}

pub(super) fn link_core<T: 'static>(
    linker: &mut wasmtime::Linker<T>,
    memory: fn(&mut T) -> &mut Memory,
) -> Result<()> {
    use wasmtime::Caller;

    linker.func_wrap(
        CORE_MODULE,
        "allocate",
        move |mut caller: Caller<'_, T>, n: i64| memory(caller.data_mut()).allocate(n),
    )?;
    linker.func_wrap(
        CORE_MODULE,
        "reallocate",
        move |mut caller: Caller<'_, T>, p: i64, n: i64| memory(caller.data_mut()).reallocate(p, n),
    )?;
    linker.func_wrap(
        CORE_MODULE,
        "release",
        move |mut caller: Caller<'_, T>, p: i64| memory(caller.data_mut()).release(p),
    )?;
    linker.func_wrap(
        CORE_MODULE,
        "read",
        move |mut caller: Caller<'_, T>, p: i64, width: i32| {
            memory(caller.data_mut()).read(p, width)
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        "write",
        move |mut caller: Caller<'_, T>, p: i64, width: i32, bits: i64| {
            memory(caller.data_mut()).write(p, width, bits)
        },
    )?;
    linker.func_wrap(
        METRICS_MODULE,
        "get-load-average",
        move |mut caller: Caller<'_, T>, p: i64, count: i32| {
            memory(caller.data_mut()).load_average(p, count)
        },
    )?;
    linker.func_wrap(METRICS_MODULE, "process-identity", process_identity)?;
    linker.func_wrap(PERF_MODULE, "attach", move |mut caller: Caller<'_, T>| {
        memory(caller.data_mut()).perf_attach()
    })?;
    linker.func_wrap(PERF_MODULE, "ticks", move |mut caller: Caller<'_, T>| {
        memory(caller.data_mut()).perf_ticks()
    })?;
    linker.func_wrap(
        PERF_MODULE,
        "create-long",
        move |mut caller: Caller<'_, T>, address, bytes, utf16, variability, units, value| {
            let name = CounterName {
                address,
                bytes,
                utf16,
            };
            memory(caller.data_mut()).perf_create_long(name, variability, units, value)
        },
    )?;
    linker.func_wrap(
        PERF_MODULE,
        "create-bytes",
        move |mut caller: Caller<'_, T>,
              address,
              bytes,
              utf16,
              variability,
              units,
              length,
              capacity| {
            let name = CounterName {
                address,
                bytes,
                utf16,
            };
            memory(caller.data_mut()).perf_create_bytes(name, variability, units, length, capacity)
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        "fill",
        move |mut caller: Caller<'_, T>, p: i64, n: i64, v: i32| {
            memory(caller.data_mut()).fill(p, n, v)
        },
    )?;
    linker.func_wrap(
        CORE_MODULE,
        "copy",
        move |mut caller: Caller<'_, T>, src: i64, dst: i64, n: i64, width: i32| {
            memory(caller.data_mut()).copy(src, dst, n, width)
        },
    )?;
    for (name, operation) in [
        (
            "is-loaded",
            Memory::mapped_is_loaded as fn(&Memory, i64, i64) -> i32,
        ),
        ("load", Memory::mapped_load),
        ("unload", Memory::mapped_unload),
        ("force", Memory::mapped_force),
    ] {
        linker.func_wrap(
            MAPPED_MODULE,
            name,
            move |mut caller: Caller<'_, T>, address: i64, length: i64| {
                operation(memory(caller.data_mut()), address, length)
            },
        )?;
    }
    linker.func_wrap(
        MAPPED_MODULE,
        "unmap",
        move |mut caller: Caller<'_, T>, address: i64, length: i64| {
            memory(caller.data_mut()).unmap(address, length)
        },
    )?;
    Ok(())
}

pub(super) fn link(linker: &mut wasmtime::component::Linker<HostState>) -> Result<()> {
    let mut interface = linker.instance(COMPONENT_INTERFACE)?;
    interface.func_wrap("allocate", |mut store, (n,): (i64,)| {
        Ok((store.data_mut().native_memory.allocate(n),))
    })?;
    interface.func_wrap("reallocate", |mut store, (p, n)| {
        Ok((store.data_mut().native_memory.reallocate(p, n)?,))
    })?;
    interface.func_wrap("release", |mut store, (p,)| {
        store.data_mut().native_memory.release(p)
    })?;
    interface.func_wrap("read", |store, (p, width)| {
        Ok((store.data().native_memory.read(p, width)?,))
    })?;
    interface.func_wrap("write", |store, (p, width, bits)| {
        store.data().native_memory.write(p, width, bits)
    })?;
    interface.func_wrap("fill", |store, (p, n, value)| {
        store.data().native_memory.fill(p, n, value)
    })?;
    interface.func_wrap("copy", |store, (src, dst, n, width)| {
        store.data().native_memory.copy(src, dst, n, width)
    })?;
    let mut metrics = linker.instance(METRICS_INTERFACE)?;
    metrics.func_wrap("get-load-average", |store, (p, count)| {
        Ok((store.data().native_memory.load_average(p, count)?,))
    })?;
    metrics.func_wrap("process-identity", |_, (kind,): (i32,)| {
        Ok((process_identity(kind),))
    })?;
    let mut perf = linker.instance(PERF_INTERFACE)?;
    perf.func_wrap("attach", |mut store, ()| {
        Ok((store.data_mut().native_memory.perf_attach()?,))
    })?;
    perf.func_wrap("ticks", |store, ()| {
        Ok((store.data().native_memory.perf_ticks(),))
    })?;
    perf.func_wrap(
        "create-long",
        |mut store, (address, bytes, utf16, variability, units, value)| {
            let name = CounterName {
                address,
                bytes,
                utf16,
            };
            Ok((store.data_mut().native_memory.perf_create_long(
                name,
                variability,
                units,
                value,
            )?,))
        },
    )?;
    perf.func_wrap(
        "create-bytes",
        |mut store, (address, bytes, utf16, variability, units, length, capacity)| {
            let name = CounterName {
                address,
                bytes,
                utf16,
            };
            Ok((store.data_mut().native_memory.perf_create_bytes(
                name,
                variability,
                units,
                length,
                capacity,
            )?,))
        },
    )?;
    let mut interface = linker.instance(MAPPED_INTERFACE)?;
    for (name, operation) in [
        (
            "is-loaded",
            Memory::mapped_is_loaded as fn(&Memory, i64, i64) -> i32,
        ),
        ("load", Memory::mapped_load),
        ("unload", Memory::mapped_unload),
        ("force", Memory::mapped_force),
    ] {
        interface.func_wrap(name, move |store, (address, length)| {
            Ok((operation(&store.data().native_memory, address, length),))
        })?;
    }
    interface.func_wrap("unmap", |mut store, (address, length)| {
        Ok((store.data_mut().native_memory.unmap(address, length),))
    })?;
    use wasmtime::component::Resource;
    use wasmtime_wasi::filesystem::Descriptor;

    linker.instance(FILE_MAPPING_INTERFACE)?.func_wrap_async(
        "map-file",
        |mut store, (descriptor, mode, position, length, sync): (Resource<Descriptor>, i32, i64, i64, i32)| {
            Box::new(async move {
                if sync != 0 {
                    return Ok((-1_i64,));
                }
                let Descriptor::File(file) = store.data().table.get(&descriptor)? else {
                    return Ok((-1_i64,));
                };
                let file = file.clone();
                let mapping = tokio::task::spawn_blocking(move || {
                    Mapping::new(file, mode, position, length)
                }).await?;
                let address = mapping.map_or(-1, |mapping| {
                    store.data_mut().native_memory.insert_mapping(mapping)
                });
                Ok((address,))
            })
        },
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn allocation_and_load_average_limits() {
        assert!(zeroed(0).is_none());
        assert!(zeroed(usize::MAX).is_none());
        assert_eq!(zeroed(17).unwrap(), [0; 17]);
        let mut sample = [42.0; 3];
        for count in [-1, 4, i32::MAX] {
            assert_eq!(read_load_average(&mut sample, count), -1);
            assert_eq!(sample, [42.0; 3]);
        }
    }

    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    #[test]
    fn load_average_only_writes_requested_samples() {
        for count in 0..=3 {
            let mut sample = [-1.0; 3];
            assert_eq!(read_load_average(&mut sample, count), count);
            let (written, untouched) = sample.split_at(count as usize);
            assert!(written.iter().all(|v| v.is_finite() && *v >= 0.0));
            assert!(untouched.iter().all(|v| *v == -1.0));
        }
    }

    #[test]
    fn rejects_unallocated_addresses_and_preserves_valid_blocks() {
        let mut memory = Memory::default();
        let old = memory.allocate(8);
        let other = memory.allocate(16);
        assert_eq!(memory.allocate(0), 0);
        assert_eq!(memory.allocate(-1), 0);
        memory.write(old, 8, 0x0102030405060708).unwrap();
        memory.write(other, 8, 17).unwrap();
        assert!(memory.copy(old, other, 9, 1).is_err());
        assert!(memory.copy(old, other, 6, 4).is_err());
        assert!(memory.write(old + 7, 2, 0).is_err());
        assert!(memory.release(old + 1).is_err());
        assert_eq!(memory.read(other, 8).unwrap(), 17);
        assert_eq!(memory.reallocate(old, i64::MAX).unwrap(), 0);
        assert_eq!(memory.read(old, 8).unwrap(), 0x0102030405060708);
        let grown = memory.reallocate(old, 16).unwrap();
        assert!(memory.read(old, 1).is_err());
        assert_eq!(memory.read(grown, 8).unwrap(), 0x0102030405060708);
        memory.copy(grown, grown + 1, 8, 2).unwrap();
        assert_eq!(memory.read(grown + 1, 8).unwrap(), 0x0201040306050807);
        memory.release(grown).unwrap();
        assert!(memory.read(grown, 1).is_err());
        assert!(memory.release(grown).is_err());
    }

    #[test]
    fn enforces_mapping_permissions_and_handles_file_truncation() {
        use wasmtime_wasi::{FsPerms, filesystem::OpenMode};

        let artifact = super::super::Temporary::create(b"abcdef").unwrap();
        let file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&artifact.0)
            .unwrap();
        let file = WasiFile::new(
            file,
            FsPerms::ReadOnly,
            OpenMode::READ | OpenMode::WRITE,
            true,
        );
        let mut memory = Memory::default();
        assert_eq!(memory.map(file.clone(), 1, 0, 6, false), -1);
        assert_eq!(memory.map(file.clone(), 2, 0, 6, false), -1);
        let address = memory.map(file.clone(), 0, 0, 6, false);
        assert!(address > 0);
        assert_eq!(memory.read(address, 1).unwrap(), i64::from(b'a'));
        assert!(memory.write(address, 1, 42).is_err());
        assert!(memory.release(address).is_err());
        assert!(memory.read(address + 5, 2).is_err());
        file.file.set_len(1).unwrap();
        assert!(memory.read(address + 1, 1).is_err());
        assert_eq!(memory.unmap(address, 6), 0);
    }
}
