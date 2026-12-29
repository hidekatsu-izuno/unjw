//! Build-only JavaFileObject and closed-output tracking for Filer.
use super::*;
pub(super) const OUTPUT: &str = "UnjwProcessorFile";
pub(super) const STREAM: &str = "UnjwProcessorStream";
pub(super) const INPUTS: &str = "UnjwProcessorInputs";
pub(super) const FILE: &str = "java/io/File";
pub(super) const PATH: &str = "java/nio/file/Path";
pub(super) const FILES: &str = "java/nio/file/Files";
pub(super) const JAVA: &str = "javax/tools/JavaFileObject";
pub(super) const FILE_KIND: &str = "javax/tools/JavaFileObject$Kind";
pub(super) const NOT_FOUND: &str = "java/io/FileNotFoundException";
pub(super) const FILER_ERROR: &str = "javax/annotation/processing/FilerException";
const SIMPLE: &str = "javax/tools/SimpleJavaFileObject";
const IN: &str = "java/io/InputStream";
const OUT: &str = "java/io/OutputStream";
const CHARSET: &str = "java/nio/charset/Charset";
const SEQ: &str = "java/lang/CharSequence";
const ZIP: &str = "java/util/zip/ZipFile";
const ENTRY: &str = "java/util/zip/ZipEntry";
const URI: &str = "java/net/URI";

pub(super) fn output() -> Result<Vec<u8>> {
    let mut b = Binding::new(OUTPUT, SIMPLE);
    let fields = [
        ("path", STR),
        ("writable", "Z"),
        ("host", ENV),
        ("typeName", STR),
    ];
    for (f, t) in fields {
        b.field(0, f, t);
    }
    for (f, t) in [
        ("opened", "Z"),
        ("data", "[B"),
        ("archive", STR),
        ("entry", ENTRY),
    ] {
        b.field(0, f, t);
    }
    let full = [STR, FILE_KIND, "Z", ENV, STR];
    b.method(PUBLIC, "<init>", &full, "V", |m| {
        m.load(0)?;
        m.literal("file:")?;
        m.load(1)?;
        for (a, z) in [("%", "%25"), (" ", "%20"), ("#", "%23"), ("?", "%3F")] {
            m.literal(a)?;
            m.literal(z)?;
            m.call(STR, "replace", &[SEQ, SEQ], STR)?;
        }
        m.concat()?;
        m.static_call(URI, "create", &[STR], URI)?;
        m.load(2)?;
        m.call(SIMPLE, "<init>", &[URI, FILE_KIND], "V")?;
        for ((f, t), i) in fields.into_iter().zip([1, 3, 4, 5]) {
            m.load(0)?;
            m.load(i)?;
            m.put(f, t)?;
        }
        m.ret("V")
    })?;
    b.method(PUBLIC, "<init>", &full[..3], "V", |m| {
        for i in 0..=3 {
            m.load(i)?;
        }
        m.null()?;
        m.null()?;
        m.call(OUTPUT, "<init>", &full, "V")?;
        m.ret("V")
    })?;
    b.method(PUBLIC, "getLastModified", &[], "J", |m| {
        let file_path = regular_path(m)?;
        m.op(0x09, 0, 2)?; // lconst_0
        m.ret("J")?;
        m.join(&[file_path])?;
        // Archive entries retain their timestamps after the ZipFile closes.
        // A generated file can change after creation, so query it on demand.
        m.get("entry", ENTRY)?;
        let file = m.branch(NULL)?;
        m.get("entry", ENTRY)?;
        m.call(ENTRY, "getTime", &[], "J")?;
        m.ret("J")?;
        m.join(&[file])?;
        m.new_object(FILE)?;
        m.get("path", STR)?;
        m.init(FILE, &[STR])?;
        m.call(FILE, "lastModified", &[], "J")?;
        m.ret("J")
    })?;
    b.method(PUBLIC, "getName", &[], STR, |m| {
        m.get("archive", STR)?;
        let archived = m.branch(NONNULL)?;
        m.get("path", STR)?;
        m.ret(STR)?;
        m.join(&[archived])?;
        m.get("archive", STR)?;
        m.append("(")?;
        m.get("path", STR)?;
        m.substring("/classpath".len())?;
        m.concat()?;
        m.append(")")?;
        m.ret(STR)
    })?;
    b.method(
        PUBLIC | crate::java::classfile::SYNCHRONIZED,
        "openOutputStream",
        &[],
        OUT,
        |m| {
            check_access(m, true)?;
            m.get("opened", "Z")?;
            let fresh = m.branch(FALSE)?;
            m.error(
                "java/io/IOException",
                "Output stream or writer has already been opened.",
            )?;
            m.join(&[fresh])?;
            m.flag("opened")?;
            m.new_object(FILE)?;
            m.get("path", STR)?;
            m.init(FILE, &[STR])?;
            m.store(1, FILE)?;
            m.load(1)?;
            m.call(FILE, "getParentFile", &[], FILE)?;
            m.call(FILE, "mkdirs", &[], "Z")?;
            m.pop()?;
            m.new_object(STREAM)?;
            m.load(0)?;
            m.new_object("java/io/FileOutputStream")?;
            m.load(1)?;
            m.init("java/io/FileOutputStream", &[FILE])?;
            m.init(STREAM, &[OUTPUT, OUT])?;
            m.ret(STREAM)
        },
    )?;
    b.method(PUBLIC, "openInputStream", &[], IN, |m| {
        check_access(m, false)?;
        m.get("data", "[B")?;
        let file = m.branch(NULL)?;
        m.new_object("java/io/ByteArrayInputStream")?;
        m.get("data", "[B")?;
        m.init("java/io/ByteArrayInputStream", &["[B"])?;
        m.ret(IN)?;
        m.join(&[file])?;
        m.new_object(FILE)?;
        m.get("path", STR)?;
        m.init(FILE, &[STR])?;
        m.call(FILE, "toPath", &[], PATH)?;
        m.integer(0)?;
        m.new_array("java/nio/file/OpenOption")?;
        m.static_call(
            FILES,
            "newInputStream",
            &[PATH, "[Ljava/nio/file/OpenOption;"],
            IN,
        )?;
        m.ret(IN)
    })?;
    for (name, result, ty, stream, open) in [
        (
            "openReader",
            "java/io/Reader",
            "java/io/InputStreamReader",
            IN,
            "openInputStream",
        ),
        (
            "openWriter",
            "java/io/Writer",
            "java/io/OutputStreamWriter",
            OUT,
            "openOutputStream",
        ),
    ] {
        let args: &[&str] = if stream == IN { &["Z"] } else { &[] };
        b.method(PUBLIC, name, args, result, |m| {
            m.new_object(ty)?;
            m.load(0)?;
            m.call(OUTPUT, open, &[], stream)?;
            utf8(m)?;
            m.init(ty, &[stream, CHARSET])?;
            m.ret(result)
        })?;
    }
    b.method(PUBLIC, "getCharContent", &["Z"], SEQ, |m| {
        check_access(m, false)?;
        m.get("data", "[B")?;
        let file = m.branch(NULL)?;
        m.new_object(STR)?;
        m.get("data", "[B")?;
        utf8(m)?;
        m.init(STR, &["[B", CHARSET])?;
        m.ret(STR)?;
        m.join(&[file])?;
        m.new_object(FILE)?;
        m.get("path", STR)?;
        m.init(FILE, &[STR])?;
        m.call(FILE, "toPath", &[], PATH)?;
        m.static_call(FILES, "readString", &[PATH], STR)?;
        m.ret(STR)
    })?;
    b.finish(25)
}

pub(super) fn utf8(m: &mut Method) -> Result<()> {
    m.get_static("java/nio/charset/StandardCharsets", "UTF_8", CHARSET)
}

fn regular_path(m: &mut Method) -> Result<usize> {
    m.get("path", STR)?;
    m.literal("/..")?;
    m.call(STR, "endsWith", &[STR], "Z")?;
    m.branch(FALSE)
}

fn check_access(m: &mut Method, write: bool) -> Result<()> {
    m.get("writable", "Z")?;
    let allowed = m.branch(if write { TRUE } else { FALSE })?;
    let message = if write {
        "FileObject was not opened for writing."
    } else {
        "FileObject was not opened for reading."
    };
    m.error("java/lang/IllegalStateException", message)?;
    m.join(&[allowed])?;
    // A directory handle must never become a host filesystem operation.
    let file_path = regular_path(m)?;
    m.error("java/io/IOException", "Is a directory")?;
    m.join(&[file_path])
}

pub(super) fn stream() -> Result<Vec<u8>> {
    let mut b = Binding::new(STREAM, OUT);
    b.field(0, "stream", OUT);
    b.field(0, "output", OUTPUT);
    b.field(0, "closed", "Z");
    b.method(0, "<init>", &[OUTPUT, OUT], "V", |m| {
        m.load(0)?;
        m.init(OUT, &[])?;
        for (i, f, t) in [(1, "output", OUTPUT), (2, "stream", OUT)] {
            m.load(0)?;
            m.load(i)?;
            m.put(f, t)?;
        }
        m.ret("V")
    })?;
    for (name, args) in [
        ("write", &["I"][..]),
        ("write", &["[B", "I", "I"][..]),
        ("flush", &[][..]),
    ] {
        b.method(PUBLIC, name, args, "V", |m| {
            m.get("stream", OUT)?;
            for i in 1..=args.len() as u16 {
                m.load(i)?;
            }
            m.call(OUT, name, args, "V")?;
            m.ret("V")
        })?;
    }
    b.method(PUBLIC, "close", &[], "V", |m| {
        m.get("closed", "Z")?;
        let open = m.branch(FALSE)?;
        m.ret("V")?;
        m.join(&[open])?;
        m.get("stream", OUT)?;
        m.call(OUT, "close", &[], "V")?;
        m.flag("closed")?;
        m.get("output", OUTPUT)?;
        m.read_from(OUTPUT, "host", ENV)?;
        m.store(1, ENV)?;
        m.load(1)?;
        let resource = m.branch(NULL)?;
        m.get("output", OUTPUT)?;
        m.call(SIMPLE, "getKind", &[], FILE_KIND)?;
        m.constant(FILE_KIND, "SOURCE")?;
        let binary = m.branch(DIFFERENT)?;
        m.load(1)?;
        m.read_from(ENV, "sources", LIST)?;
        m.get("output", OUTPUT)?;
        m.read_from(OUTPUT, "path", STR)?;
        m.substring("/generated/".len())?;
        m.change(LIST, "add")?;
        m.join(&[binary])?;
        for (field, ty, value, op) in [
            ("unclosed", SET, "typeName", "remove"),
            ("generated", LIST, "path", "add"),
        ] {
            m.load(1)?;
            m.read_from(ENV, field, ty)?;
            m.get("output", OUTPUT)?;
            m.read_from(OUTPUT, value, STR)?;
            m.change(ty, op)?;
        }
        m.join(&[resource])?;
        m.ret("V")
    })?;
    b.finish(25)
}

pub(super) fn inputs() -> Result<Vec<u8>> {
    let mut b = Binding::new(INPUTS, OBJ);
    for field in ["modules", "versions"] {
        b.field(PUBLIC, field, LIST);
    }
    b.method(PUBLIC, "<init>", &[], "V", |m| {
        m.load(0)?;
        m.init(OBJ, &[])?;
        for field in ["modules", "versions"] {
            m.initialize(field, LIST, ARRAY_LIST)?;
        }
        m.ret("V")
    })?;
    b.method(PUBLIC, "readIndex", &[], "V", |m| {
        m.path("/generated/.unjw-inputs")?;
        m.static_call(FILES, "readAllLines", &[PATH], LIST)?;
        m.for_each(1, |m| {
            m.load(0)?;
            m.next(1)?;
            m.cast(STR)?;
            m.literal("\t")?;
            m.integer(-1)?;
            m.call(STR, "split", &[STR, "I"], STRINGS)?;
            m.call(INPUTS, "index", &[STRINGS], "V")
        })?;
        m.ret("V")
    })?;
    b.method(0, "index", &[STRINGS], "V", |m| {
        m.load(1)?;
        m.integer(0)?;
        m.op(0x32, 2, 1)?;
        m.equals("I")?;
        let version = m.branch(FALSE)?;
        m.get("modules", LIST)?;
        index_part(m, 1)?;
        m.change(LIST, "add")?;
        m.get("versions", LIST)?;
        m.create("java/util/HashMap")?;
        m.change(LIST, "add")?;
        m.ret("V")?;
        m.join(&[version])?;
        m.get("versions", LIST)?;
        m.get("versions", LIST)?;
        m.interface(LIST, "size", &[], "I")?;
        m.integer(1)?;
        m.op(0x64, 2, 1)?;
        m.interface(LIST, "get", &["I"], OBJ)?;
        m.cast(MAP)?;
        index_part(m, 1)?;
        index_part(m, 2)?;
        m.interface(MAP, "put", &[OBJ, OBJ], OBJ)?;
        m.pop()?;
        m.ret("V")
    })?;
    let args = [STR, STR, FILE_KIND];
    b.method(PUBLIC, "lookup", &args, JAVA, |m| {
        m.load(1)?;
        m.call(STR, "isEmpty", &[], "Z")?;
        let unnamed = m.branch(TRUE)?;
        m.get("modules", LIST)?;
        m.load(1)?;
        m.interface(LIST, "contains", &[OBJ], "Z")?;
        let found = m.branch(TRUE)?;
        m.fail(FILER_ERROR, 1)?;
        m.join(&[unnamed, found])?;
        for i in 0..=3 {
            m.load(i)?;
        }
        m.call(INPUTS, "find", &args, JAVA)?;
        m.store(4, JAVA)?;
        m.load(4)?;
        let present = m.branch(NONNULL)?;
        m.fail(NOT_FOUND, 2)?;
        m.join(&[present])?;
        m.load(4)?;
        m.ret(JAVA)
    })?;
    b.method(PUBLIC, "find", &args, JAVA, |m| {
        m.load(2)?;
        m.substring("/classpath/".len())?;
        m.store(4, STR)?;
        m.integer(0)?;
        m.store(5, "I")?;
        m.null()?;
        m.store(6, JAVA)?;
        let start = m.loop_start()?;
        m.load(5)?;
        m.get("modules", LIST)?;
        m.interface(LIST, "size", &[], "I")?;
        let done = m.branch(0xa2)?;
        m.load(1)?;
        m.get("modules", LIST)?;
        m.load(5)?;
        m.interface(LIST, "get", &["I"], OBJ)?;
        m.call(STR, "equals", &[OBJ], "Z")?;
        let skip = m.branch(FALSE)?;
        for i in [0, 2, 3, 4, 5] {
            m.load(i)?;
        }
        m.call(INPUTS, "readEntry", &[STR, FILE_KIND, STR, "I"], JAVA)?;
        m.store(6, JAVA)?;
        m.load(6)?;
        let found = m.branch(NONNULL)?;
        m.join(&[skip])?;
        m.load(5)?;
        m.integer(1)?;
        m.op(0x60, 2, 1)?;
        m.store(5, "I")?;
        m.repeat(start)?;
        m.join(&[done, found])?;
        m.load(6)?;
        m.ret(JAVA)
    })?;
    b.method(0, "readEntry", &[STR, FILE_KIND, STR, "I"], JAVA, |m| {
        m.get("versions", LIST)?;
        m.load(4)?;
        m.interface(LIST, "get", &["I"], OBJ)?;
        m.cast(MAP)?;
        m.load(3)?;
        m.interface(MAP, "get", &[OBJ], OBJ)?;
        m.cast(STR)?;
        m.store(5, STR)?;
        m.load(5)?;
        let selected = m.branch(NONNULL)?;
        m.load(3)?;
        m.store(5, STR)?;
        m.join(&[selected])?;
        m.literal("/generated/.unjw-input-")?;
        m.load(4)?;
        m.static_call(STR, "valueOf", &["I"], STR)?;
        m.concat()?;
        m.append(".jar")?;
        m.store(6, STR)?;
        m.null()?;
        m.store(7, OUTPUT)?;
        m.new_object(ZIP)?;
        m.load(6)?;
        m.init(ZIP, &[STR])?;
        m.store(8, ZIP)?;
        let zip_start = m.position();
        m.load(8)?;
        m.load(5)?;
        m.call(ZIP, "getEntry", &[STR], ENTRY)?;
        m.store(9, ENTRY)?;
        m.load(9)?;
        let absent = m.branch(NULL)?;
        m.load(9)?;
        m.call(ENTRY, "isDirectory", &[], "Z")?;
        let directory = m.branch(TRUE)?;
        m.new_object(OUTPUT)?;
        m.load(1)?;
        m.load(2)?;
        m.integer(0)?;
        m.init(OUTPUT, &[STR, FILE_KIND, "Z"])?;
        m.store(7, OUTPUT)?;
        m.load(7)?;
        m.load(6)?;
        m.put_on(OUTPUT, "archive", STR)?;
        m.load(7)?;
        m.load(9)?;
        m.put_on(OUTPUT, "entry", ENTRY)?;
        m.load(8)?;
        m.load(9)?;
        m.call(ZIP, "getInputStream", &[ENTRY], IN)?;
        m.store(10, IN)?;
        let stream_start = m.position();
        m.load(7)?;
        m.load(10)?;
        m.call(IN, "readAllBytes", &[], "[B")?;
        m.put_on(OUTPUT, "data", "[B")?;
        let read = close_resource(m, stream_start, 10, IN)?;
        m.end_scope(9);
        m.join(&[absent, directory, read])?;
        let closed = close_resource(m, zip_start, 8, ZIP)?;
        m.join(&[closed])?;
        m.load(7)?;
        m.ret(JAVA)
    })?;
    b.finish(25)
}
fn index_part(m: &mut Method, i: i32) -> Result<()> {
    m.load(1)?;
    m.integer(i)?;
    m.op(0x32, 2, 1)?;
    m.static_call(MODEL, "decode", &[STR], STR)
}

// As in try-with-resources, preserve the primary exception if close also fails.
// The resource must be the last local still in scope.
fn close_resource(m: &mut Method, start: usize, slot: u16, ty: &str) -> Result<usize> {
    const THROWABLE: &str = "java/lang/Throwable";
    let end = m.position();
    m.load(slot)?;
    m.call(ty, "close", &[], "V")?;
    let done = m.branch(0xa7)?;
    m.catch(start, end, THROWABLE)?;
    m.store(slot + 1, THROWABLE)?;
    let cleanup = m.position();
    m.load(slot)?;
    m.call(ty, "close", &[], "V")?;
    let closed = m.position();
    let rethrow = m.branch(0xa7)?;
    m.catch(cleanup, closed, THROWABLE)?;
    m.load(slot + 1)?;
    m.op(0x5f, 2, 2)?;
    m.call(THROWABLE, "addSuppressed", &[THROWABLE], "V")?;
    m.join(&[rethrow])?;
    m.load(slot + 1)?;
    m.op(0xbf, 1, 0)?;
    m.end_scope(slot as usize);
    Ok(done)
}
