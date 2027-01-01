//! The diagnostic string reports stored alignments and explicitly set sizes.
use super::*;
use unjw_swing::api::{component::COMPONENT as C, maps::MAP_FIELDS};
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! invoke {
        ($n:expr,$k:expr,$sig:expr) => {
            Call(l.virtual_call(class, &method($n, $k, $sig), false)?.0)
        };
    }
    macro_rules! val {
        ($d:expr) => {
            Call(l.call(class, &method("java/lang/String", "valueOf", $d), false)?)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! read {
        ($k:expr,$d:expr) => {
            field(class, slot(l, class, m, C, $k, $d)?, 0, &mut c)
        };
    }
    let concat = invoke!(
        "java/lang/String",
        "concat",
        "(Ljava/lang/String;)Ljava/lang/String;"
    );
    let int = val!("(I)Ljava/lang/String;");
    let object = val!("(Ljava/lang/Object;)Ljava/lang/String;");
    let string = BlockType::Result(PAYLOAD);
    c.extend([
        LocalGet(0),
        invoke!(C, "getName", "()Ljava/lang/String;"),
        LocalTee(1),
        RefIsNull,
        If(string),
        lit!(""),
        Else,
        LocalGet(1),
        End,
    ]);
    for (sep, k) in [
        (",", "getX"),
        (",", "getY"),
        (",", "getWidth"),
        ("x", "getHeight"),
    ] {
        c.extend([
            lit!(sep),
            concat.clone(),
            LocalGet(0),
            invoke!(C, k, "()I"),
            int.clone(),
            concat.clone(),
        ]);
    }
    for (k, label) in [
        ("isValid", ",invalid"),
        ("isVisible", ",hidden"),
        ("isEnabled", ",disabled"),
    ] {
        c.extend([
            LocalGet(0),
            invoke!(C, k, "()Z"),
            If(string),
            lit!(""),
            Else,
            lit!(label),
            End,
            concat.clone(),
        ]);
    }
    for k in ["alignmentX", "alignmentY"] {
        c.extend([lit!(format!(",{k}=")), concat.clone()]);
        read!(k, "F");
        c.extend([val!("(F)Ljava/lang/String;"), concat.clone()]);
    }
    c.extend([lit!(",border="), concat.clone()]);
    read!("Border", "Ljavax/swing/border/Border;");
    c.extend([
        LocalTee(1),
        RefIsNull,
        If(string),
        lit!(""),
        Else,
        LocalGet(1),
        LocalGet(0),
        RefEq,
        If(string),
        lit!("this"),
        Else,
        LocalGet(1),
        object.clone(),
        End,
        End,
        concat.clone(),
        lit!(",flags="),
        concat.clone(),
    ]);
    read!("explicitUIProperties", "I");
    c.extend([I32Const(15), I32And, I32Const(24), I32Shl]);
    for (k, b) in [
        ("DoubleBuffered", 0),
        ("Opaque", 3),
        ("printing", 11),
        ("printingAll", 12),
        ("InheritsPopupMenu", 23),
    ] {
        read!(k, "Z");
        c.extend([I32Const(b), I32Shl, I32Or]);
    }
    for (i, (key, _, _)) in MAP_FIELDS.iter().enumerate() {
        read!(&format!("{key}Created"), "Z");
        c.extend([I32Const(i as i32 + 5), I32Shl, I32Or]);
    }
    c.extend([
        LocalGet(0),
        invoke!(C, "isRequestFocusEnabled", "()Z"),
        I32Eqz,
        I32Const(22),
        I32Shl,
        I32Or,
        int,
        concat.clone(),
    ]);
    for (key, label) in [
        ("Maximum", "maximum"),
        ("Minimum", "minimum"),
        ("Preferred", "preferred"),
    ] {
        c.extend([
            lit!(format!(",{label}Size=")),
            concat.clone(),
            LocalGet(0),
            invoke!(C, &format!("is{key}SizeSet"), "()Z"),
            If(string),
            LocalGet(0),
            invoke!(C, &format!("get{key}Size"), "()Ljava/awt/Dimension;"),
            object.clone(),
            Else,
            lit!(""),
            End,
            concat.clone(),
        ]);
    }
    c.push(End);
    Ok(Body::new(vec![PAYLOAD], c))
}
