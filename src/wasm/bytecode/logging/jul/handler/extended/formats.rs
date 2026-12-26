use super::*;
use crate::wasm::bytecode::{boxing::Primitive, documents::Class as D};
const STR: Builtin = Builtin::String;
const PROPERTY: &str = "(Ljava/lang/String;)Ljava/lang/String;";
const DEFAULT: &str = "%1$tb %1$td, %1$tY %1$tl:%1$tM:%1$tS %1$Tp %2$s%n%4$s: %5$s%6$s%n";
const FORMAT_KEY: &str = "java.util.logging.SimpleFormatter.format";

pub(super) fn emit<R: Read + Seek>(
    method: Method,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match method {
        Method::SimpleInit => {
            let manager = Builtin::Logging(LogManager);
            c.extend([
                Call(word(FORMAT_KEY, l)),
                Call(static_call(
                    class,
                    Builtin::System,
                    "getProperty",
                    PROPERTY,
                    l,
                )?),
                Tee(1),
                W::RefIsNull,
                W::If(E),
                Call(static_call(
                    class,
                    manager,
                    "getLogManager",
                    "()Ljava/util/logging/LogManager;",
                    l,
                )?),
                Call(word(FORMAT_KEY, l)),
                Call(virtual_call(manager, "getProperty", PROPERTY, l)?),
                Set(1),
                W::End,
                Get(1),
                W::RefIsNull,
                W::If(E),
                Call(word(DEFAULT, l)),
                Set(1),
                W::End,
            ]);
            put(class, 0, 0, [Get(1)], c);
            return Ok(vec![PAYLOAD]);
        }
        Method::Simple => return simple(class, l, c),
        Method::XmlInit => {}
        Method::Xml => return xml(class, l, c),
        Method::Head => {
            let charset = Builtin::Document(D::Charset);
            c.extend([
                Call(word("<?xml version=\"1.0\" encoding=\"", l)),
                Get(1),
                Call(virtual_call(HANDLER, "getEncoding", STRING, l)?),
                Tee(2),
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
                Call(static_call(
                    class,
                    charset,
                    "defaultCharset",
                    "()Ljava/nio/charset/Charset;",
                    l,
                )?),
                W::Else,
                Get(2),
                Call(static_call(
                    class,
                    charset,
                    "forName",
                    "(Ljava/lang/String;)Ljava/nio/charset/Charset;",
                    l,
                )?),
                W::End,
                Call(virtual_call(charset, "name", STRING, l)?),
                Call(word(
                    "\" standalone=\"no\"?>\n<!DOCTYPE log SYSTEM \"logger.dtd\">\n<log>\n",
                    l,
                )),
                Call(l.concatenate_strings(3)),
            ]);
            return Ok(vec![PAYLOAD]);
        }
        Method::Tail => c.push(Call(word("</log>\n", l))),
        _ => unreachable!(),
    }
    Ok(vec![])
}

fn simple<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    let get = |key: &str, l: &mut Linker<R>| virtual_call(RECORD, key, STRING, l);
    let logger = get("getLoggerName", l)?;
    let (date, new_date) = collections::constructor(class, Builtin::Date, "(J)V", l)?;
    c.extend([
        W::StructNewDefault(date),
        Tee(2),
        Get(1),
        Call(virtual_call(RECORD, "getMillis", "()J", l)?),
        Call(new_date),
        Get(1),
        Call(get("getSourceClassName", l)?),
        Tee(3),
        W::RefIsNull,
        W::If(E),
        Get(1),
        Call(logger),
        Set(3),
        W::Else,
        Get(1),
        Call(get("getSourceMethodName", l)?),
        Tee(4),
        W::RefIsNull,
        W::I32Eqz,
        W::If(E),
        Get(3),
        Call(word(" ", l)),
        Get(4),
        Call(l.concatenate_strings(3)),
        Set(3),
        W::End,
        W::End,
        Call(word("", l)),
        Set(4),
        Get(1),
        Call(virtual_call(
            RECORD,
            "getThrown",
            "()Ljava/lang/Throwable;",
            l,
        )?),
        Tee(5),
        W::RefIsNull,
        W::I32Eqz,
        W::If(E),
    ]);
    let sw = Builtin::Document(D::StringWriter);
    let pw = Builtin::Writer(writers::Class::PrintWriter);
    let (s, si) = collections::constructor(class, sw, "()V", l)?;
    let (p, pi) = collections::constructor(class, pw, "(Ljava/io/Writer;)V", l)?;
    c.extend([
        W::StructNewDefault(s),
        Tee(6),
        Call(si),
        W::StructNewDefault(p),
        Tee(7),
        Get(6),
        Call(pi),
        Get(7),
        Call(virtual_call(pw, "println", "()V", l)?),
        Get(5),
        Get(7),
        Call(virtual_call(
            Builtin::Throwable,
            "printStackTrace",
            "(Ljava/io/PrintWriter;)V",
            l,
        )?),
        Get(7),
        Call(virtual_call(pw, "close", "()V", l)?),
        Get(6),
        Call(virtual_call(sw, "toString", STRING, l)?),
        Set(4),
        W::End,
    ]);
    field(class, 0, 0, c);
    c.extend([
        Get(2),
        Get(3),
        Get(1),
        Call(logger),
        Get(1),
        Call(virtual_call(RECORD, "getLevel", LEVEL, l)?),
        Call(virtual_call(
            Builtin::LoggingLevel,
            "getLocalizedName",
            STRING,
            l,
        )?),
        Get(0),
        Get(1),
        Call(virtual_call(FMT, "formatMessage", FORMAT, l)?),
        Get(4),
        W::ArrayNewFixed {
            array_type_index: l.classes.load("[Ljava/lang/Object;")?,
            array_size: 6,
        },
        Call(static_call(
            class,
            STR,
            "format",
            "(Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;",
            l,
        )?),
    ]);
    Ok(vec![PAYLOAD; 6])
}

fn tag<R: Read + Seek>(tag: &str, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    element(tag, "  ", l, c)
}
fn element<R: Read + Seek>(tag: &str, indent: &str, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        Tee(3),
        W::RefIsNull,
        W::I32Eqz,
        W::If(E),
        Get(2),
        Call(word(&format!("{indent}<{tag}>"), l)),
        Get(3),
        // Keep a log record readable even when a field contains non-XML text.
        Call(word(r"[\x00-\x08\x0B\x0C\x0E-\x1F\x{D800}-\x{DFFF}\x{FFFE}\x{FFFF}]", l)),
        Call(word("\u{fffd}", l)),
        Call(virtual_call(
            STR,
            "replaceAll",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
            l,
        )?),
    ]);
    for (from, to) in [("&", "&amp;"), ("<", "&lt;"), (">", "&gt;")] {
        c.extend([
            Call(word(from, l)),
            Call(word(to, l)),
            Call(virtual_call(
                STR,
                "replace",
                "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;",
                l,
            )?),
        ]);
    }
    c.extend([
        Call(word(&format!("</{tag}>\n"), l)),
        Call(l.concatenate_strings(4)),
        Set(2),
        W::End,
    ]);
    Ok(())
}
fn xml<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    let long = static_call(
        class,
        Builtin::Wrapper(Primitive::Long),
        "toString",
        "(J)Ljava/lang/String;",
        l,
    )?;
    let int = static_call(
        class,
        Builtin::Wrapper(Primitive::Int),
        "toString",
        "(I)Ljava/lang/String;",
        l,
    )?;
    c.extend([Call(word("<record>\n", l)), Set(2)]);
    if l.classes.target_release() >= 9 {
        c.extend([
            Get(1),
            Call(virtual_call(
                RECORD,
                "getInstant",
                "()Ljava/time/Instant;",
                l,
            )?),
            Set(4),
        ]);
    } else {
        c.extend([
            Get(1),
            Call(virtual_call(RECORD, "getMillis", "()J", l)?),
            Call(static_call(
                class,
                Builtin::Instant,
                "ofEpochMilli",
                "(J)Ljava/time/Instant;",
                l,
            )?),
            Set(4),
        ]);
    }
    c.extend([
        Get(4),
        Call(virtual_call(Builtin::Instant, "toString", STRING, l)?),
    ]);
    tag("date", l, c)?;
    c.extend([
        Get(1),
        Call(virtual_call(RECORD, "getMillis", "()J", l)?),
        Call(long),
    ]);
    tag("millis", l, c)?;
    c.extend([
        Get(4),
        Call(virtual_call(Builtin::Instant, "getNano", "()I", l)?),
        I(1000000),
        W::I32RemU,
        Tee(5),
        W::If(E),
        Get(5),
        Call(int),
    ]);
    tag("nanos", l, c)?;
    c.extend([
        W::End,
        Get(1),
        Call(virtual_call(RECORD, "getSequenceNumber", "()J", l)?),
        Call(long),
    ]);
    tag("sequence", l, c)?;
    for (key, name) in [
        ("getLoggerName", "logger"),
        ("getLevel", "level"),
        ("getSourceClassName", "class"),
        ("getSourceMethodName", "method"),
    ] {
        c.push(Get(1));
        if name == "level" {
            c.extend([
                Call(virtual_call(RECORD, key, LEVEL, l)?),
                Call(virtual_call(Builtin::LoggingLevel, "toString", STRING, l)?),
            ]);
        } else {
            c.push(Call(virtual_call(RECORD, key, STRING, l)?));
        }
        tag(name, l, c)?;
    }
    c.push(Get(1));
    if l.classes.target_release() >= 17 {
        c.extend([
            Call(virtual_call(RECORD, "getLongThreadID", "()J", l)?),
            Call(long),
        ]);
    } else {
        c.extend([
            Call(virtual_call(RECORD, "getThreadID", "()I", l)?),
            Call(int),
        ]);
    }
    tag("thread", l, c)?;
    c.extend([
        Get(0),
        Get(1),
        Call(virtual_call(FMT, "formatMessage", FORMAT, l)?),
    ]);
    tag("message", l, c)?;
    details(int, l, c)?;
    c.extend([
        Get(2),
        Call(word("</record>\n", l)),
        Call(l.concatenate_strings(2)),
    ]);
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
    ])
}
fn append<R: Read + Seek>(s: &str, l: &mut Linker<R>, c: &mut Code) {
    c.extend([
        Get(2),
        Call(word(s, l)),
        Call(l.concatenate_strings(2)),
        Set(2),
    ]);
}
fn array(class: u32, c: &mut Code) {
    c.extend([
        Set(4),
        I(0),
        Set(5),
        W::Block(E),
        W::Loop(E),
        Get(5),
        Get(4),
        cast(class),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        Get(4),
        cast(class),
        Get(5),
        W::ArrayGet(class),
        Set(6),
        Get(5),
        I(1),
        W::I32Add,
        Set(5),
    ]);
}
fn details<R: Read + Seek>(int: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let message = virtual_call(RECORD, "getMessage", STRING, l)?;
    c.extend([
        Get(1),
        Call(virtual_call(RECORD, "getResourceBundle", BUNDLE, l)?),
        Tee(4),
        W::RefIsNull,
        W::I32Eqz,
        W::If(E),
    ]);
    protect(c);
    c.extend([
        Get(4),
        Get(1),
        Call(message),
        Call(virtual_call(RESOURCE_BUNDLE, "getString", PROPERTY, l)?),
        W::RefIsNull,
        W::I32Eqz,
        W::If(E),
        Get(1),
        Call(message),
    ]);
    tag("key", l, c)?;
    c.extend([
        Get(1),
        Call(virtual_call(RECORD, "getResourceBundleName", STRING, l)?),
    ]);
    tag("catalog", l, c)?;
    c.extend([W::End, W::Br(2)]);
    exceptions::close_catch(c);
    c.extend([
        W::Drop,
        W::End,
        W::End,
        Get(1),
        Call(virtual_call(
            RECORD,
            "getParameters",
            "()[Ljava/lang/Object;",
            l,
        )?),
        Tee(4),
        W::RefIsNull,
        W::I32Eqz,
        W::If(E),
        Get(1),
        Call(message),
        I('{' as i32),
        Call(virtual_call(STR, "indexOf", "(I)I", l)?),
        I(-1),
        W::I32Eq,
        W::If(E),
        Get(4),
    ]);
    array(l.classes.load("[Ljava/lang/Object;")?, c);
    protect(c);
    c.extend([
        Get(6),
        Call(virtual_call(Builtin::Object, "toString", STRING, l)?),
        Set(7),
        W::Br(2),
    ]);
    exceptions::close_catch(c);
    c.extend([W::Drop, Call(word("???", l)), Set(7), W::End, Get(7)]);
    tag("param", l, c)?;
    c.extend([
        W::Br(0),
        W::End,
        W::End,
        W::End,
        W::End,
        Get(1),
        Call(virtual_call(
            RECORD,
            "getThrown",
            "()Ljava/lang/Throwable;",
            l,
        )?),
        Tee(4),
        W::RefIsNull,
        W::I32Eqz,
        W::If(E),
    ]);
    append("  <exception>\n", l, c);
    c.extend([
        Get(4),
        Call(virtual_call(Builtin::Throwable, "toString", STRING, l)?),
    ]);
    element("message", "    ", l, c)?;
    c.extend([
        Get(4),
        Call(virtual_call(
            Builtin::Throwable,
            "getStackTrace",
            "()[Ljava/lang/StackTraceElement;",
            l,
        )?),
    ]);
    array(l.classes.load("[Ljava/lang/StackTraceElement;")?, c);
    append("    <frame>\n", l, c);
    for (name, method) in [("class", "getClassName"), ("method", "getMethodName")] {
        c.extend([
            Get(6),
            Call(virtual_call(Builtin::StackTraceElement, method, STRING, l)?),
        ]);
        element(name, "      ", l, c)?;
    }
    let line = virtual_call(Builtin::StackTraceElement, "getLineNumber", "()I", l)?;
    c.extend([
        Get(6),
        Call(line),
        I(0),
        W::I32GeS,
        W::If(E),
        Get(6),
        Call(line),
        Call(int),
    ]);
    element("line", "      ", l, c)?;
    c.push(W::End);
    append("    </frame>\n", l, c);
    c.extend([W::Br(0), W::End, W::End]);
    append("  </exception>\n", l, c);
    c.push(W::End);
    Ok(())
}
