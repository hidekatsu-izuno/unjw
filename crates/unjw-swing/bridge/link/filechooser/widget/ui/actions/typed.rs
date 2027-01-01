//! Input processing used by BasicFileChooserUI's approve action. Relative
//! names in a quoted list resolve against the view's own directory listing.
use super::*;
const STRING: &str = "java/lang/String";
const CONCAT: &str = "(Ljava/lang/String;)Ljava/lang/String;";
const TEST: &str = "(Ljava/lang/String;)Z";

pub(super) fn names<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
    locals: &mut Vec<ValType>,
) -> Result<()> {
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! sort {
        () => {
            stat!("java/util/Arrays", "sort", "([Ljava/lang/Object;)V")
        };
    }
    // names, children, index, child index, candidate, original string length
    locals.extend([PAYLOAD, PAYLOAD, INT, INT, PAYLOAD, INT]);
    let names = l.classes.load("[Ljava/lang/String;")?;
    let files = l.classes.load(FILES)?;
    c.extend([
        LocalGet(6),
        lit!("~/"),
        call!(STRING, "startsWith", TEST),
        LocalGet(6),
        lit!("~"),
        call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
        I32Or,
        If(EMPTY),
        lit!("user.home"),
        stat!("java/lang/System", "getProperty", CONCAT),
        LocalGet(6),
        I32Const(1),
        call!(STRING, "substring", "(I)Ljava/lang/String;"),
        call!(STRING, "concat", CONCAT),
        LocalSet(6),
        End,
        Block(EMPTY),
        LocalGet(3),
        call!(CHOOSER, "isMultiSelectionEnabled", "()Z"),
        I32Eqz,
        BrIf(0),
        LocalGet(6),
        call!(STRING, "length", "()I"),
        LocalTee(14),
        I32Const(1),
        I32LeS,
        BrIf(0),
        LocalGet(6),
        lit!("\""),
        call!(STRING, "startsWith", TEST),
        I32Eqz,
        BrIf(0),
        LocalGet(6),
        lit!("\""),
        call!(STRING, "endsWith", TEST),
        I32Eqz,
        BrIf(0),
        LocalGet(6),
        I32Const(1),
        LocalGet(14),
        I32Const(1),
        I32Sub,
        call!(STRING, "substring", "(II)Ljava/lang/String;"),
        lit!("\" \""),
        call!(STRING, "split", "(Ljava/lang/String;)[Ljava/lang/String;"),
        LocalTee(9),
        sort!(),
        LocalGet(9),
        cast(names),
        ArrayLen,
        l.new_array(files),
        LocalSet(7),
        Block(EMPTY),
        Loop(EMPTY),
        LocalGet(11),
        LocalGet(9),
        cast(names),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(4),
        LocalGet(9),
        cast(names),
        LocalGet(11),
        ArrayGet(names),
        LocalTee(6),
        call!(SYSTEM, "createFileObject", FROM_PATH),
        LocalTee(5),
        call!(FILE, "isAbsolute", "()Z"),
        I32Eqz,
        If(EMPTY),
        LocalGet(10),
        RefIsNull,
        If(EMPTY),
        LocalGet(4),
        LocalGet(3),
        call!(CHOOSER, "getCurrentDirectory", GET_FILE),
        I32Const(0),
        call!(SYSTEM, "getFiles", "(Ljava/io/File;Z)[Ljava/io/File;"),
        LocalTee(10),
        sort!(),
        End,
        I32Const(0),
        LocalSet(12),
        Block(EMPTY),
        Loop(EMPTY),
        LocalGet(12),
        LocalGet(10),
        cast(files),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(10),
        cast(files),
        LocalGet(12),
        ArrayGet(files),
        LocalTee(13),
        call!(FILE, "getName", GET_TEXT),
        LocalGet(6),
        call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
        If(EMPTY),
        LocalGet(13),
        LocalSet(5),
        Br(2),
        End,
        LocalGet(12),
        I32Const(1),
        I32Add,
        LocalSet(12),
        Br(0),
        End,
        End,
        End,
        LocalGet(7),
        cast(files),
        LocalGet(11),
        LocalGet(5),
        ArraySet(files),
        LocalGet(11),
        I32Const(1),
        I32Add,
        LocalSet(11),
        Br(0),
        End,
        End,
        LocalGet(2),
        call!(BASIC, "resetGlobFilter", "()V"),
        LocalGet(11),
        I32Eqz,
        If(EMPTY),
        LocalGet(3),
        RefNull(NULL_REF),
        call!(CHOOSER, "setSelectedFiles", SET_FILES),
        LocalGet(3),
        call!(CHOOSER, "cancelSelection", "()V"),
        Return,
        End,
        LocalGet(3),
        LocalGet(7),
        call!(CHOOSER, "setSelectedFiles", SET_FILES),
        LocalGet(3),
        LocalGet(7),
        call!(CHOOSER, "setSelectedFiles", SET_FILES),
        LocalGet(3),
        call!(CHOOSER, "approveSelection", "()V"),
        Return,
        End,
    ]);
    Ok(())
}
