//! URLClassLoader's pre-24 code-source grants. Computing a permission never
//! opens a remote stream or gives Wasmtime an additional filesystem preopen.
use super::*;
use crate::wasm::bytecode::{instant::static_call, security_domain::Class as Security};

const SOURCE: Builtin = Builtin::SecurityDomain(Security::CodeSource);
const FILE: Builtin = Builtin::SecurityDomain(Security::FilePermission);
const SOCKET: Builtin = Builtin::SecurityDomain(Security::SocketPermission);
const PERMISSION: Builtin = Builtin::SecurityDomain(Security::Permission);
const COLLECTION: Builtin = Builtin::SecurityDomain(Security::PermissionCollection);
const GET_PERMISSION: &str = "()Ljava/security/Permission;";
const OPEN: &str = "()Ljava/net/URLConnection;";
const URL: &str = "()Ljava/net/URL;";

fn create<R: Read + Seek>(
    class: u32,
    kind: Builtin,
    target: u32,
    name: u32,
    actions: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (ty, init) =
        collections::constructor(class, kind, "(Ljava/lang/String;Ljava/lang/String;)V", l)?;
    c.extend([
        W::StructNewDefault(ty),
        W::LocalTee(target),
        W::LocalGet(name),
        W::Call(concat::word(actions, l)),
        W::Call(init),
    ]);
    Ok(())
}

fn file_name<R: Read + Seek>(url: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    let string = l.runtime_string();
    let chars = l.classes.load("[C")?;
    c.extend([
        W::LocalGet(url),
        W::Call(virtual_call(Builtin::Url, "toExternalForm", STRING, l)?),
    ]);
    c.extend(standard::backing(string, chars));
    c.extend([
        W::I32Const(crate::wasm::archive_runtime::url::LOCAL_FILE),
        W::I32Const(i32::from(l.classes.target_release())),
        W::Call(l.import(Import::UrlText)),
        W::LocalTee(url),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(
        l.exception(Builtin::IOException),
        W::Call(concat::word("Invalid local file URL", l)),
        c,
    );
    c.extend([W::End, W::LocalGet(url), cast(chars), W::StructNew(string)]);
    Ok(())
}

pub(in crate::wasm::bytecode::resource) fn connection<R: Read + Seek>(
    class: u32,
    base: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    match l.classes.builtin(class) {
        Some(Builtin::FileUrlConnection) => {
            field(base, 0, 0, c);
            c.push(W::LocalSet(1));
            file_name(1, l, c)?;
            c.push(W::LocalSet(1));
            create(class, FILE, 2, 1, "read", l, c)?;
        }
        Some(Builtin::HttpUrlConnection | Builtin::LiveHttpUrlConnection | Builtin::LiveHttpsUrlConnection) => {
            field(base, 0, 0, c);
            c.extend([
                W::LocalTee(1),
                W::Call(virtual_call(Builtin::Url, "getHost", STRING, l)?),
                W::Call(concat::word(":", l)),
                W::LocalGet(1),
                W::Call(virtual_call(Builtin::Url, "getPort", "()I", l)?),
                W::LocalTee(3),
                W::I32Const(0),
                W::I32LtS,
                W::If(BlockType::Result(ValType::I32)),
                // OpenJDK's HTTP permission uses port 80 for an omitted port,
                // including requests delegated by the HTTPS handler.
                W::I32Const(80),
                W::Else,
                W::LocalGet(3),
                W::End,
                W::Call(static_call(
                    class,
                    Builtin::Wrapper(crate::wasm::bytecode::boxing::Primitive::Int),
                    "toString",
                    "(I)Ljava/lang/String;",
                    l,
                )?),
                W::Call(l.concatenate_strings(3)),
                W::LocalSet(1),
            ]);
            create(class, SOCKET, 2, 1, "connect", l, c)?;
        }
        Some(Builtin::ArchiveJarUrlConnection) => {
            c.extend([
                W::LocalGet(0),
                W::Call(virtual_call(
                    Builtin::JarUrlConnection,
                    "getJarFileURL",
                    URL,
                    l,
                )?),
                W::Call(virtual_call(Builtin::Url, "openConnection", OPEN, l)?),
                W::Call(virtual_call(
                    Builtin::UrlConnection,
                    "getPermission",
                    GET_PERMISSION,
                    l,
                )?),
            ]);
            return Ok(vec![]);
        }
        _ => {
            let (ty, init) = collections::constructor(
                class,
                Builtin::SecurityDomain(Security::AllPermission),
                "()V",
                l,
            )?;
            c.extend([W::StructNewDefault(ty), W::LocalTee(2), W::Call(init)]);
        }
    }
    c.push(W::LocalGet(2));
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I32])
}

pub(super) fn loader<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const RESULT: u32 = 2;
    const LOCATION: u32 = 3;
    const CONN: u32 = 4;
    const GRANT: u32 = 5;
    const NAME: u32 = 6;
    nonnull(1, l, c);
    let parent = MethodRef {
        class: SECURE.name().into(),
        name: "getPermissions".into(),
        descriptor: security::PERMISSIONS_DESCRIPTOR.into(),
    };
    c.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(l.special_call(class, &parent, false)?.0),
    ]);
    if l.classes.target_release() >= 24 {
        return Ok(vec![]);
    }
    c.extend([
        W::LocalSet(RESULT),
        W::LocalGet(1),
        W::Call(virtual_call(SOURCE, "getLocation", URL, l)?),
        W::LocalSet(LOCATION),
    ]);
    nonnull(LOCATION, l, c);
    // IOException during lookup still permits the file/host fallback. Runtime
    // exceptions from custom URL handlers must escape.
    c.push(W::Block(BlockType::Empty));
    exceptions::open_catch(c);
    c.extend([
        W::LocalGet(LOCATION),
        W::Call(virtual_call(Builtin::Url, "openConnection", OPEN, l)?),
        W::LocalTee(CONN),
        W::Call(virtual_call(
            Builtin::UrlConnection,
            "getPermission",
            GET_PERMISSION,
            l,
        )?),
        W::LocalSet(GRANT),
        W::Br(2),
    ]);
    exceptions::close_catch(c);
    c.push(W::LocalTee(NAME));
    let io = l.classes.load_builtin(Builtin::IOException);
    l.type_test(io, c);
    c.extend([
        W::BrIf(0),
        W::LocalGet(NAME),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    c.push(W::LocalGet(CONN));
    let jar = l.classes.load_builtin(Builtin::JarUrlConnection);
    l.type_test(jar, c);
    c.extend([
        W::If(BlockType::Empty),
        W::LocalGet(CONN),
        W::Call(virtual_call(
            Builtin::JarUrlConnection,
            "getJarFileURL",
            URL,
            l,
        )?),
        W::LocalSet(LOCATION),
        W::End,
    ]);
    c.extend([
        W::LocalGet(GRANT),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(LOCATION),
        W::Call(virtual_call(Builtin::Url, "getProtocol", STRING, l)?),
        W::Call(concat::word("file", l)),
        W::Call(l.string_equals()),
        W::If(BlockType::Empty),
    ]);
    file_name(LOCATION, l, c)?;
    c.push(W::LocalSet(NAME));
    create(class, FILE, GRANT, NAME, "read", l, c)?;
    c.extend([W::End, W::End]);
    let file = l.classes.load_builtin(FILE);
    c.push(W::LocalGet(GRANT));
    l.type_test(file, c);
    c.extend([
        W::If(BlockType::Empty),
        W::LocalGet(GRANT),
        W::Call(virtual_call(PERMISSION, "getName", STRING, l)?),
        W::LocalTee(NAME),
        W::Call(concat::word("/", l)),
        W::Call(virtual_call(
            Builtin::String,
            "endsWith",
            "(Ljava/lang/String;)Z",
            l,
        )?),
        W::If(BlockType::Empty),
        W::LocalGet(NAME),
        W::Call(concat::word("-", l)),
        W::Call(l.concatenate_strings(2)),
        W::LocalSet(NAME),
    ]);
    create(class, FILE, GRANT, NAME, "read", l, c)?;
    c.extend([
        W::End,
        W::Else,
        W::LocalGet(LOCATION),
        W::Call(virtual_call(Builtin::Url, "getHost", STRING, l)?),
        W::LocalTee(NAME),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(NAME),
        W::Call(virtual_call(Builtin::String, "isEmpty", "()Z", l)?),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    create(class, SOCKET, GRANT, NAME, "connect,accept", l, c)?;
    c.extend([
        W::End,
        W::End,
        W::End,
        W::LocalGet(GRANT),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(RESULT),
        W::LocalGet(GRANT),
        W::Call(virtual_call(
            COLLECTION,
            "add",
            "(Ljava/security/Permission;)V",
            l,
        )?),
        W::End,
        W::LocalGet(RESULT),
    ]);
    Ok(vec![PAYLOAD; 5])
}
