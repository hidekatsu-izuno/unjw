//! Native subprocess capabilities for embedded CLI launches.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use crate::runtime_cli::MutexExt;
mod exec_options;

use std::{
    collections::{HashMap, VecDeque},
    io::{Read, Write},
    path::PathBuf,
    process::{Child, ChildStdin, Command, ExitStatus, Stdio},
    sync::{Arc, Condvar, Mutex},
};

use unjw::wasm::archive_runtime::{Import, MODULE, process as abi};
use wasmtime::{AsContextMut, Caller, ExternRef, Linker, Result, Val, error::Context};

use super::{
    Runtime,
    http::{GuestArray, array, char_array, string},
};
use crate::runtime_cli::http_io::GuestBytes;

const PIPE_CAPACITY: usize = 64 * 1024;
use crate::runtime_cli::archive::Handle;

#[derive(Clone, Default)]
pub(in crate::runtime_cli) struct Capabilities {
    // Only the command launcher opts into unrestricted execution on omission.
    pub(crate) unrestricted: bool,
    pub(crate) programs: HashMap<String, PathBuf>,
    pub(crate) directory: Option<PathBuf>,
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ProcessEnvironment.name(),
        move |mut caller: Caller<'_, T>, result: GuestArray, chars: GuestArray| {
            let values = child_environment(runtime(caller.data_mut()));
            let mut entries = Vec::with_capacity(values.len() * 2);
            for (name, value) in values {
                for text in [name, value] {
                    let value = char_array(&mut caller, &chars, text.encode_utf16())?;
                    entries.push(Val::AnyRef(Some(value.into())));
                }
            }
            array(&mut caller, &result, &entries)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ProcessStartRedirected.name(),
        move |mut caller: Caller<'_, T>,
              argv: GuestArray,
              env: Option<GuestArray>,
              directory: Option<GuestArray>,
              chars: GuestArray,
              release: i32,
              input: i32,
              source: Option<GuestArray>,
              output: i32,
              destination: Option<GuestArray>,
              error: i32,
              errors: Option<GuestArray>,
              merge: i32| {
            let redirects = Redirects::new(
                &mut caller,
                input,
                source,
                output,
                destination,
                error,
                errors,
                merge,
            )?;
            launch(
                caller, runtime, argv, env, directory, chars, release, redirects,
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ProcessStartStage.name(),
        move |mut caller: Caller<'_, T>,
              argv: GuestArray,
              env: Option<GuestArray>,
              directory: Option<GuestArray>,
              chars: GuestArray,
              release: i32,
              input: i32,
              source: Option<GuestArray>,
              output: i32,
              destination: Option<GuestArray>,
              error: i32,
              errors: Option<GuestArray>,
              merge: i32,
              previous: Option<Handle>,
              more: i32| {
            let mut redirects = Redirects::new(
                &mut caller,
                input,
                source,
                output,
                destination,
                error,
                errors,
                merge,
            )?;
            if let Some(previous) = previous {
                // A stage's unread stdout belongs to the child until transferred.
                // No guest buffer, reader thread or numeric descriptor is involved.
                redirects.upstream = Some(
                    process(&caller, &previous)?
                        .child
                        .lock_unpoisoned()
                        .stdout
                        .take()
                        .context("pipeline source is not available")?,
                );
            }
            redirects.intermediate = more != 0;
            launch(
                caller, runtime, argv, env, directory, chars, release, redirects,
            )
        },
    )?;
    // Lookup is restricted to children of this Runtime. Never turn a guest
    // supplied numeric PID into an OS handle or signal an arbitrary process.
    linker.func_wrap(
        MODULE,
        Import::ProcessFind.name(),
        move |mut caller: Caller<'_, T>, pid: i64, next: i32| -> Result<Option<Handle>> {
            let found = runtime(caller.data_mut())
                .process_children
                .iter()
                .filter_map(std::sync::Weak::upgrade)
                .filter_map(|p| {
                    let mut child = p.child.lock_unpoisoned();
                    let id = i64::from(child.id());
                    if (if next != 0 { id > pid } else { id == pid })
                        && matches!(child.try_wait(), Ok(None))
                    {
                        drop(child);
                        Some((id, p))
                    } else {
                        None
                    }
                })
                .min_by_key(|(id, _)| *id);
            found
                .map(|(_, p)| ExternRef::new(&mut caller, p))
                .transpose()
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ProcessIdentity.name(),
        |caller: Caller<'_, T>, handle: Option<Handle>, op: i32| -> Result<i64> {
            let Some(handle) = handle else {
                return Ok(match op {
                    0 => std::process::id().into(),
                    1 => 1,
                    _ => -1,
                });
            };
            let p = process(&caller, &handle)?;
            let mut child = p.child.lock_unpoisoned();
            Ok(match op {
                0 => child.id().into(),
                1 => i64::from(matches!(child.try_wait(), Ok(None))),
                2 => p.args.len() as i64,
                3 => p.started,
                4 | 5 if matches!(child.try_wait(), Ok(None)) => {
                    i64::from(terminate(&mut child, op == 5))
                }
                _ => 0,
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ProcessArgument.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         index: i32,
         chars: GuestArray|
         -> Result<GuestArray> {
            let p = process(&caller, &handle)?;
            let text = match index {
                -2 => std::iter::once(&p.command)
                    .chain(&p.args)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(" "),
                -1 => p.command.clone(),
                i => p
                    .args
                    .get(i as usize)
                    .context("invalid subprocess argument index")?
                    .clone(),
            };
            char_array(&mut caller, &chars, text.encode_utf16())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ProcessStatus.name(),
        |caller: Caller<'_, T>, handle: Handle| -> Result<(i32, i32)> {
            let process = process(&caller, &handle)?;
            let result = process.child.lock_unpoisoned().try_wait();
            Ok(match result {
                Ok(Some(exit)) => (abi::DONE, status(exit)),
                Ok(None) => (abi::PENDING, 0),
                Err(_) => (abi::IO, 0),
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ProcessAction.name(),
        |caller: Caller<'_, T>, handle: Handle, action: i32| {
            let process = process(&caller, &handle)?;
            match action {
                abi::STDIN => {
                    process.stdin.lock_unpoisoned().take();
                }
                abi::STDOUT => process.stdout.close(),
                abi::STDERR => process.stderr.close(),
                abi::DESTROY | abi::DESTROY_FORCIBLY | abi::ABORT_STAGE => {
                    process.stdin.lock_unpoisoned().take();
                    let mut child = process.child.lock_unpoisoned();
                    terminate(&mut child, action != abi::DESTROY);
                    if action == abi::ABORT_STAGE {
                        child.stdout.take();
                        let _ = child.wait();
                        process.stdout.close();
                        process.stderr.close();
                    }
                    // destroy requests termination; readers still own the
                    // output pipes, including data from a TERM handler.
                }
                _ => return Err(wasmtime::Error::msg("invalid subprocess action")),
            }
            Ok(())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ProcessAvailable.name(),
        |caller: Caller<'_, T>, handle: Handle, stream: i32| {
            Ok(process(&caller, &handle)?.pipe(stream)?.available())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ProcessRead.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         stream: i32,
         destination: Option<GuestArray>,
         offset: i32,
         length: i32| {
            let destination = destination
                .as_ref()
                .map(|array| GuestBytes::new(&caller, array, offset, length))
                .transpose()?;
            let size = destination
                .as_ref()
                .map_or(1, GuestBytes::len)
                .min(PIPE_CAPACITY);
            let read = process(&caller, &handle)?.pipe(stream)?.read(size);
            match read {
                ReadResult::Bytes(data) => {
                    if let Some(destination) = destination {
                        destination.copy_from(&mut caller, 0, &data)?;
                        Ok(data.len() as i32)
                    } else {
                        Ok(i32::from(data[0]))
                    }
                }
                ReadResult::Status(status) => Ok(status),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ProcessWrite.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         source: Option<GuestArray>,
         offset: i32,
         length: i32| {
            let source = source
                .as_ref()
                .map(|array| GuestBytes::new(&caller, array, offset, length))
                .transpose()?;
            let process = process(&caller, &handle)?.stdin.clone();
            let mut stdin = process.lock_unpoisoned();
            let Some(stdin) = &mut *stdin else {
                return Ok(abi::IO);
            };
            let mut buffer = [0; 8192];
            let length = if let Some(source) = source {
                let length = buffer.len().min(source.len());
                source.copy_to(&mut caller, 0, &mut buffer[..length])?;
                length
            } else {
                buffer[0] = offset as u8;
                1
            };
            Ok(match stdin.write(&buffer[..length]) {
                Ok(0) if length != 0 => abi::IO,
                Ok(count) => count as i32,
                Err(error)
                    if matches!(
                        error.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted
                    ) =>
                {
                    abi::PENDING
                }
                Err(_) => abi::IO,
            })
        },
    )?;
    Ok(())
}

fn launch<T: 'static>(
    mut caller: Caller<'_, T>,
    runtime: fn(&mut T) -> &mut Runtime,
    argv: GuestArray,
    env: Option<GuestArray>,
    directory: Option<GuestArray>,
    chars: GuestArray,
    release: i32,
    redirects: Redirects,
) -> Result<(Option<Handle>, Option<GuestArray>, Option<GuestArray>)> {
    let arguments = strings(&mut caller, &argv)?;
    let environment = env.map(|env| strings(&mut caller, &env)).transpose()?;
    let directory = directory.map(|dir| string(&mut caller, &dir)).transpose()?;
    let name = arguments
        .first()
        .context("process command has no program")?;
    if arguments.iter().any(|argument| argument.contains('\0')) {
        let message = "invalid null character in command".encode_utf16();
        return Ok((None, Some(char_array(&mut caller, &chars, message)?), None));
    }
    match spawn(
        runtime(caller.data_mut()),
        name,
        &arguments[1..],
        environment,
        directory.as_deref(),
        redirects,
    ) {
        Ok(child) => Ok((Some(ExternRef::new(&mut caller, child)?), None, None)),
        Err(error) => {
            let cause = exec_options::launch_error(error, release);
            let location = directory.map_or_else(String::new, |directory| {
                format!(" (in directory \"{directory}\")")
            });
            let message = format!("Cannot run program \"{name}\"{location}: {cause}");
            Ok((
                None,
                Some(char_array(&mut caller, &chars, message.encode_utf16())?),
                Some(char_array(&mut caller, &chars, cause.encode_utf16())?),
            ))
        }
    }
}

#[derive(Default)]
struct Redirects {
    input: (i32, Option<String>),
    output: (i32, Option<String>),
    error: (i32, Option<String>),
    merge: bool,
    upstream: Option<std::process::ChildStdout>,
    intermediate: bool,
}

impl Redirects {
    fn new<T>(
        caller: &mut Caller<'_, T>,
        input: i32,
        source: Option<GuestArray>,
        output: i32,
        destination: Option<GuestArray>,
        error: i32,
        errors: Option<GuestArray>,
        merge: i32,
    ) -> Result<Self> {
        let mut path = |a: Option<GuestArray>| a.map(|a| string(&mut *caller, &a)).transpose();
        Ok(Self {
            input: (input, path(source)?),
            output: (output, path(destination)?),
            error: (error, path(errors)?),
            merge: merge != 0,
            ..Self::default()
        })
    }
}

fn redirect(
    runtime: &Runtime,
    (tag, path): (i32, Option<String>),
    input: bool,
) -> std::io::Result<Stdio> {
    use std::io::{Error, ErrorKind};
    let invalid = || Error::new(ErrorKind::InvalidInput, "invalid process redirect");
    match tag {
        0 => Ok(Stdio::piped()),
        1 => Ok(Stdio::inherit()),
        5 if !input => Ok(Stdio::null()),
        2..=4 if input == (tag == 2) => {
            let path = path.ok_or_else(invalid)?;
            exec_options::redirect_file(runtime, &path, tag).map(Stdio::from)
        }
        _ => Err(invalid()),
    }
}

// Duplicate the same open file description in the parent. Both streams
// share a file offset or pipe, including when the next stage takes stdout.
#[cfg(unix)]
fn merged_output(
    command: &mut Command,
    runtime: &Runtime,
    (tag, path): (i32, Option<String>),
) -> std::io::Result<Option<std::process::ChildStdout>> {
    use std::io::{Error, ErrorKind};
    use std::os::fd::{AsFd, OwnedFd};

    let invalid = || Error::new(ErrorKind::InvalidInput, "invalid process redirect");
    match tag {
        0 => {
            let (reader, writer) = std::io::pipe()?;
            command.stdout(writer.try_clone()?).stderr(writer);
            return Ok(Some(OwnedFd::from(reader).into()));
        }
        1 => {
            let output = std::io::stdout().as_fd().try_clone_to_owned()?;
            command.stdout(Stdio::inherit()).stderr(output);
        }
        3 | 4 => {
            let file = exec_options::redirect_file(runtime, &path.ok_or_else(invalid)?, tag)?;
            command.stdout(file.try_clone()?).stderr(file);
        }
        5 => {
            command.stdout(Stdio::null()).stderr(Stdio::null());
        }
        _ => return Err(invalid()),
    }
    Ok(None)
}

#[cfg(not(unix))]
fn merged_output(
    _: &mut Command,
    _: &Runtime,
    _: (i32, Option<String>),
) -> std::io::Result<Option<std::process::ChildStdout>> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "merged output unavailable",
    ))
}

fn strings(caller: &mut impl AsContextMut, input: &GuestArray) -> Result<Vec<String>> {
    let entries = crate::runtime_cli::archive::object::rooted_elems(input, caller.as_context_mut())?;
    entries
        .iter()
        .map(|entry| {
            let chars = entry
                .unwrap_anyref()
                .context("null child process argument")?
                .rooted_array(caller.as_context_mut())?
                .context("expected process text")?;
            string(caller, &chars)
        })
        .collect()
}

fn child_environment(runtime: &Runtime) -> HashMap<String, String> {
    runtime
        .environment
        .iter()
        .filter(|(key, _)| {
            !key.starts_with(unjw::wasm::SYSTEM_PROPERTY_ENV_PREFIX)
                && key.as_str() != unjw::wasm::archive_runtime::ASSERTION_OPTIONS_ENV
        })
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

fn spawn(
    runtime: &mut Runtime,
    name: &str,
    argv: &[String],
    env: Option<Vec<String>>,
    directory: Option<&str>,
    redirects: Redirects,
) -> std::io::Result<Arc<HostProcess>> {
    use std::io::{Error, ErrorKind};
    let program = if runtime.processes.unrestricted {
        std::path::Path::new(name)
    } else {
        runtime.processes.programs.get(name).ok_or_else(|| {
            Error::new(
                ErrorKind::PermissionDenied,
                "subprocess capability not granted",
            )
        })?.as_path()
    };
    let authorized = child_environment(runtime);
    let env = if let Some(env) = &env {
        let pairs = env.chunks_exact(2);
        if !pairs.remainder().is_empty()
            || pairs
                .clone()
                .any(|pair| authorized.get(&pair[0]) != Some(&pair[1]))
        {
            return Err(Error::new(
                ErrorKind::PermissionDenied,
                "subprocess environment capability not granted",
            ));
        }
        pairs
            .map(|pair| (pair[0].clone(), pair[1].clone()))
            .collect()
    } else {
        authorized
    };
    let mut command = Command::new(program);
    command.args(argv).env_clear().envs(env);
    exec_options::directory(&mut command, runtime, directory)?;
    let input = match redirects.upstream {
        Some(pipe) => Stdio::from(pipe),
        None => redirect(runtime, redirects.input, true)?,
    };
    command.stdin(input);
    let merged = if redirects.merge {
        merged_output(&mut command, runtime, redirects.output)?
    } else {
        command
            .stdout(redirect(runtime, redirects.output, false)?)
            .stderr(redirect(runtime, redirects.error, false)?);
        None
    };
    let mut child = command.spawn()?;
    // Drop both parent copies of the writer before waiting for pipe EOF.
    drop(command);
    if let Some(reader) = merged {
        child.stdout = Some(reader);
    }
    let process = attach_child(child, name, argv, redirects.intermediate)?;
    runtime.process_children.retain(|p| p.strong_count() != 0);
    runtime.process_children.push(Arc::downgrade(&process));
    Ok(process)
}

fn attach_child(
    mut child: Child,
    name: &str,
    argv: &[String],
    intermediate: bool,
) -> std::io::Result<Arc<HostProcess>> {
    // The child owns an intermediate stdout until the next pipeline stage.
    let stdout = if intermediate {
        None
    } else {
        child.stdout.take()
    };
    let stderr = child.stderr.take();
    // Establish ownership before any fallible pipe setup. On failure Drop
    // wakes an already started reader and terminates and reaps the child.
    let process = Arc::new(HostProcess {
        command: name.to_owned(),
        args: argv.to_vec(),
        started: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64,
        stdin: Arc::new(Mutex::new(child.stdin.take())),
        child: Mutex::new(child),
        stdout: Pipe::default(),
        stderr: Pipe::default(),
    });
    if let Some(stdin) = process.stdin.lock_unpoisoned().as_ref() {
        configure_stdin(stdin)?;
    }
    process.stdout.start(stdout)?;
    process.stderr.start(stderr)?;
    Ok(process)
}

#[cfg(unix)]
fn configure_stdin(stdin: &ChildStdin) -> std::io::Result<()> {
    use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl};
    fcntl_setfl(stdin, fcntl_getfl(stdin)? | OFlags::NONBLOCK)?;
    Ok(())
}

#[cfg(not(unix))]
fn configure_stdin(_: &ChildStdin) -> std::io::Result<()> {
    Ok(())
}

fn terminate(child: &mut Child, force: bool) -> bool {
    #[cfg(unix)]
    if !force {
        if matches!(child.try_wait(), Ok(None)) {
            // The child remains owned and unreaped while the process mutex is held.
            use rustix::process::{Pid, Signal, kill_process};
            return kill_process(Pid::from_child(child), Signal::TERM).is_ok();
        }
        return false;
    }
    #[cfg(not(unix))]
    let _ = force;
    child.kill().is_ok()
}

fn process<'a, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a HostProcess> {
    crate::runtime_cli::archive::host_ref_opt::<Arc<HostProcess>, _>(caller, &handle)?
        .map(Arc::as_ref)
        .context("invalid subprocess handle")
}

fn status(exit: ExitStatus) -> i32 {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        return exit
            .code()
            .unwrap_or_else(|| 128 + exit.signal().unwrap_or_default());
    }
    #[cfg(not(unix))]
    exit.code().unwrap_or(-1)
}

pub(super) struct HostProcess {
    command: String,
    args: Vec<String>,
    started: i64,
    child: Mutex<Child>,
    stdin: Arc<Mutex<Option<ChildStdin>>>,
    stdout: Pipe,
    stderr: Pipe,
}

impl HostProcess {
    fn pipe(&self, stream: i32) -> Result<&Pipe> {
        match stream {
            abi::STDOUT => Ok(&self.stdout),
            abi::STDERR => Ok(&self.stderr),
            _ => Err(wasmtime::Error::msg("invalid subprocess pipe")),
        }
    }
}

impl Drop for HostProcess {
    fn drop(&mut self) {
        self.stdout.close();
        self.stderr.close();
        let child = self.child.get_mut_unpoisoned();
        let _ = child.kill();
        let _ = child.wait();
    }
}

enum ReadResult {
    Bytes(Vec<u8>),
    Status(i32),
}

#[derive(Default)]
struct PipeBuffer {
    data: VecDeque<u8>,
    closed: bool,
    end: Option<i32>,
}

#[derive(Clone, Default)]
struct Pipe(Arc<(Mutex<PipeBuffer>, Condvar)>);

impl Pipe {
    fn start(&self, source: Option<impl Read + Send + 'static>) -> std::io::Result<()> {
        let Some(mut source) = source else {
            self.0.0.lock_unpoisoned().end = Some(abi::EOF);
            return Ok(());
        };
        #[cfg(all(test, unix))]
        tests::check_reader_start()?;
        let state = Arc::clone(&self.0);
        std::thread::Builder::new().spawn(move || {
            let (lock, notify) = state.as_ref();
            let mut bytes = [0; 8192];
            loop {
                let result = source.read(&mut bytes);
                let mut pipe = lock.lock_unpoisoned();
                match result {
                    Ok(0) => {
                        pipe.end = Some(abi::EOF);
                        break;
                    }
                    Ok(count) => {
                        pipe = notify
                            .wait_while(pipe, |pipe| {
                                !pipe.closed && pipe.data.len() + count > PIPE_CAPACITY
                            })
                            .unwrap_or_else(|error| error.into_inner());
                        if pipe.closed {
                            break;
                        }
                        pipe.data.extend(&bytes[..count]);
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(_) => {
                        pipe.end = Some(abi::IO);
                        break;
                    }
                }
            }
        })?;
        Ok(())
    }

    fn available(&self) -> i32 {
        let pipe = self.0.0.lock_unpoisoned();
        if pipe.closed {
            abi::IO
        } else {
            pipe.data.len() as i32
        }
    }

    fn read(&self, size: usize) -> ReadResult {
        let mut pipe = self.0.0.lock_unpoisoned();
        if pipe.closed {
            return ReadResult::Status(abi::IO);
        }
        if pipe.data.is_empty() {
            return ReadResult::Status(pipe.end.unwrap_or(abi::PENDING));
        }
        let size = size.min(pipe.data.len());
        let bytes = pipe.data.drain(..size).collect();
        self.0.1.notify_one();
        ReadResult::Bytes(bytes)
    }

    fn close(&self) {
        let mut pipe = self.0.0.lock_unpoisoned();
        pipe.closed = true;
        pipe.data.clear();
        self.0.1.notify_one();
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::io::{Error, ErrorKind};

    // Fail the selected reader without exhausting the host thread quota.
    thread_local! {
        static FAIL_AT: Cell<usize> = const { Cell::new(0) };
    }

    pub(super) fn check_reader_start() -> std::io::Result<()> {
        let remaining = FAIL_AT.get();
        if remaining == 0 {
            return Ok(());
        }
        FAIL_AT.set(remaining - 1);
        if remaining == 1 {
            return Err(Error::from(ErrorKind::WouldBlock));
        }
        Ok(())
    }

    #[test]
    fn failed_reader_start_reaps_child_and_allows_retry() {
        let launch = || {
            Command::new("cat")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        };
        for fail_at in [1, 2] {
            let child = launch();
            let pid = rustix::process::Pid::from_raw(child.id() as i32).unwrap();
            FAIL_AT.set(fail_at);
            let result = attach_child(child, "cat", &[], false);
            assert_eq!(result.err().unwrap().kind(), ErrorKind::WouldBlock);
            assert_eq!(
                rustix::process::waitpid(Some(pid), rustix::process::WaitOptions::NOHANG)
                    .unwrap_err(),
                rustix::io::Errno::CHILD
            );
        }
        let process = attach_child(launch(), "cat", &[], false).unwrap();
        process.stdin.lock_unpoisoned().take();
        assert!(process.child.lock_unpoisoned().wait().unwrap().success());
    }
}
