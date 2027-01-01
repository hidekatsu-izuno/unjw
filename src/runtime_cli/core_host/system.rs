//! System registrations shared by the normal host and native images.
//! The descriptor overrides shadow WASI functions and must follow the
//! Preview 1 registrations. They form one ordered group with proc_exit.
use super::*;
use unjw::wasm::nio_file_abi;
use wasmtime_wasi::{I32Exit, p1};

pub(in crate::runtime_cli) type System = fn(&mut Linker<Host>, bool) -> Result<()>;

macro_rules! system_groups {
    ($($name:ident => $register:expr,)+) => {
        $(
            #[inline(never)]
            fn $name(linker: &mut Linker<Host>, exit: bool) -> Result<()> {
                let bind: System = $register;
                bind(linker, exit)
            }
        )+
        pub(in crate::runtime_cli) const SYSTEM_GROUPS: &[System] = &[$($name),+];
        #[cfg(feature = "compiler")]
        pub(in crate::runtime_cli) const SYSTEM_NAMES: &[&str] = &[$(stringify!($name)),+];
    };
}

system_groups! {
    system_group_wasi => wasi_and_aliases,
    system_group_unix_query => unix_query,
    system_group_container => container,
    system_group_heap => |linker, _| {
        heap::link_core(linker)?;
        Ok(())
    },
    system_group_finalization => |linker, _| {
        finalization::link(linker, |host| &mut host.archive.finalizers)?;
        Ok(())
    },
    system_group_network => |linker, _| {
        network::link_core(linker, |host| &mut host.network)?;
        Ok(())
    },
    system_group_proxies => |linker, _| {
        network::link_core_proxies(linker, |host| (&mut host.network, &mut host.wasi))?;
        Ok(())
    },
    system_group_datagrams => |linker, _| {
        crate::runtime_cli::datagrams::link_core(linker, |host| {
            (&mut host.datagrams, &mut host.native_memory)
        })?;
        Ok(())
    },
    system_group_selector => |linker, _| {
        crate::runtime_cli::datagrams::selector::link_core(linker, |host| {
            (&mut host.datagrams, &mut host.native_memory)
        })?;
        Ok(())
    },
    system_group_pipe => |linker, _| {
        crate::runtime_cli::datagrams::pipe::link_core(linker, |host| &mut host.datagrams)?;
        Ok(())
    },
    system_group_inherited => |linker, _| {
        crate::runtime_cli::datagrams::inherited::link_core(linker, |host| &mut host.datagrams)?;
        Ok(())
    },
    system_group_tcp => |linker, _| {
        crate::runtime_cli::datagrams::tcp::link_core(linker, |host| &mut host.datagrams)?;
        Ok(())
    },
    system_group_options => |linker, _| {
        crate::runtime_cli::datagrams::options::link_core(linker, |host| &mut host.datagrams)?;
        Ok(())
    },
    system_group_native_tcp => |linker, _| {
        crate::runtime_cli::datagrams::native_tcp::link_core(linker, |host| &mut host.datagrams)?;
        Ok(())
    },
    system_group_multicast => |linker, _| {
        crate::runtime_cli::datagrams::multicast::link_core(linker, |host| &mut host.datagrams)?;
        Ok(())
    },
    system_group_unix_domain => |linker, _| {
        crate::runtime_cli::datagrams::unix_domain::link_core(linker, |host| {
            (
                &mut host.datagrams,
                &mut host.native_memory,
                &host.archive.mounts,
            )
        })?;
        Ok(())
    },
    system_group_poll => |linker, _| {
        crate::runtime_cli::datagrams::selector::link_poll_core(linker, |host| {
            (&mut host.datagrams, &mut host.native_memory)
        })?;
        Ok(())
    },
    system_group_timezone => |linker, _| {
        timezone::link_core(linker, |host| (&mut host.timezone, &mut host.wasi))?;
        Ok(())
    },
    system_group_memory => |linker, _| {
        native_memory::link_core(linker, |host| &mut host.native_memory)?;
        Ok(())
    },
    system_group_channel => |linker, _| {
        crate::runtime_cli::file_channel::link_core(linker, |host| &host.native_memory)?;
        Ok(())
    },
    system_group_checksum => |linker, _| {
        checksum::link_core(linker, |host| &host.native_memory)?;
        Ok(())
    },
    system_group_zip => |linker, _| {
        zip_stream::link_core(linker, |host| (&host.zip_streams, &host.native_memory))?;
        Ok(())
    },
    system_group_terminal => |linker, _| {
        terminal_echo::link_core(linker, |host| &mut host.terminal_echo)?;
        Ok(())
    },
    system_group_signals => |linker, _| {
        signals::link_core(linker, |host| &mut host.archive.signals)?;
        Ok(())
    },
    system_group_mapped_files => register_native_memory_files,
    system_group_locks => register_file_locks_files,
    system_group_direct_files => register_direct_files,
    system_group_copy_files => register_file_copy_files,
}

fn wasi_and_aliases(linker: &mut Linker<Host>, process_exit: bool) -> Result<()> {
    p1::add_to_linker_sync(linker, |host: &mut Host| &mut host.wasi)?;
    descriptor_aliases::link(linker)?;
    if process_exit {
        // Wasmtime's Preview 1 shim otherwise rejects exit statuses from 126 to 255.
        linker.allow_shadowing(true);
        linker.func_wrap(
            "wasi_snapshot_preview1",
            "proc_exit",
            |status: i32| -> wasmtime::Result<()> { Err(I32Exit(status & 255).into()) },
        )?;
        linker.allow_shadowing(false);
    }
    Ok(())
}

fn unix_query(linker: &mut Linker<Host>, _: bool) -> Result<()> {
    linker.func_wrap(unix_filesystem::CORE_MODULE, "query-at", query_at)?;
    Ok(())
}

fn container(linker: &mut Linker<Host>, _: bool) -> Result<()> {
    linker.func_wrap(
        container_metrics::CORE_MODULE,
        "query",
        |mut caller: Caller<'_, Host>, kind: i32| {
            let host = caller.data_mut();
            let snapshot = host
                .container_metrics
                .get_or_insert_with(|| container_metrics::Snapshot::capture(&host.archive.mounts));
            snapshot.query(kind)
        },
    )?;
    Ok(())
}

fn register_native_memory_files(linker: &mut Linker<Host>, _: bool) -> Result<()> {
    linker.func_wrap(
        native_memory::MAPPED_MODULE,
        "track-file-open-start",
        |mut caller: Caller<'_, Host>| {
            let host = caller.data_mut();
            host.files_before_open.clear();
            host.files_before_open
                .extend(host.wasi.filesystem().table.iter_mut().map(|(id, _)| id));
        },
    )?;
    linker.func_wrap(
        native_memory::MAPPED_MODULE,
        "track-file-open-end",
        |mut caller: Caller<'_, Host>, fd: i32| {
            finish_file_open(caller.data_mut(), fd);
        },
    )?;
    linker.func_wrap(native_memory::MAPPED_MODULE, "map-file", map_file)?;
    Ok(())
}

fn register_file_locks_files(linker: &mut Linker<Host>, _: bool) -> Result<()> {
    linker.func_wrap(
        file_locks::CORE_MODULE,
        "lock",
        |mut caller: Caller<'_, Host>,
         fd: i32,
         blocking: i32,
         start: i64,
         length: i64,
         shared: i32| {
            let host = caller.data_mut();
            let Some(file) = opened_file(host, fd) else {
                return nio_file_abi::LOCK_FAILED;
            };
            wasmtime_wasi::runtime::in_tokio(host.file_locks.lock(
                &file,
                blocking != 0,
                start,
                length,
                shared != 0,
            ))
        },
    )?;
    linker.func_wrap(
        file_locks::CORE_MODULE,
        "unlock",
        |mut caller: Caller<'_, Host>, fd: i32, start: i64, length: i64| {
            let host = caller.data_mut();
            let Some(file) = opened_file(host, fd) else {
                return nio_file_abi::LOCK_FAILED;
            };
            host.file_locks.unlock(&file.file, start, length)
        },
    )?;
    linker.func_wrap(
        file_locks::CORE_MODULE,
        "close",
        |mut caller: Caller<'_, Host>, fd: i32| {
            let host = caller.data_mut();
            if host.descriptor_aliases.is_duplicated(fd) {
                return 0;
            }
            release_tracked_file(host, fd)
        },
    )?;
    Ok(())
}

fn register_direct_files(linker: &mut Linker<Host>, _: bool) -> Result<()> {
    linker.func_wrap(
        direct::CORE_MODULE,
        "enable",
        |mut caller: Caller<'_, Host>, fd: i32, append: i32| {
            let host = caller.data_mut();
            let Some(file) = opened_file(host, fd) else {
                return -1;
            };
            host.direct_files.enable(&file, append != 0)
        },
    )?;
    linker.func_wrap(
        direct::CORE_MODULE,
        "active",
        |mut caller: Caller<'_, Host>, fd: i32| {
            let host = caller.data_mut();
            i32::from(
                !host.direct_files.is_empty()
                    && opened_file(host, fd)
                        .is_some_and(|file| host.direct_files.get(&file.file).is_some()),
            )
        },
    )?;
    linker.func_wrap(
        direct::CORE_MODULE,
        "transfer",
        |mut caller: Caller<'_, Host>,
         fd: i32,
         address: i64,
         count: i32,
         offset: i64,
         flags: i32| {
            let host = caller.data_mut();
            let Some(file) =
                opened_file(host, fd).and_then(|file| host.direct_files.get(&file.file).cloned())
            else {
                return Ok(nio_file_abi::FAILED);
            };
            wasmtime_wasi::runtime::in_tokio(file.transfer(
                &mut host.native_memory,
                address,
                count,
                offset,
                flags,
            ))
        },
    )?;
    Ok(())
}

fn register_file_copy_files(linker: &mut Linker<Host>, _: bool) -> Result<()> {
    linker.func_wrap(
        file_copy::CORE_MODULE,
        "copy-range",
        |mut caller: Caller<'_, Host>,
         source: i32,
         target: i32,
         read_at: i64,
         write_at: i64,
         count: i64| {
            let host = caller.data_mut();
            let (Some(source), Some(target)) =
                (opened_file(host, source), opened_file(host, target))
            else {
                return Ok(nio_file_abi::UNSUPPORTED_CASE);
            };
            if host.direct_files.get(&source.file).is_some()
                || host.direct_files.get(&target.file).is_some()
            {
                return Ok(nio_file_abi::UNSUPPORTED_CASE);
            }
            wasmtime_wasi::runtime::in_tokio(file_copy::transfer(
                source, target, read_at, write_at, count,
            ))
        },
    )?;
    linker.func_wrap(
        file_copy::CORE_MODULE,
        "identity",
        |mut caller: Caller<'_, Host>, fd: i32| {
            opened_file(caller.data_mut(), fd)
                .as_ref()
                .and_then(file_copy::identity)
                .map_or((1_i32, 0_i64, 0_i64), |(device, inode)| {
                    (0, device as i64, inode as i64)
                })
        },
    )?;
    Ok(())
}
