//! Public mutable definitions used by the HTML document type parser.
use super::*;
pub const CONSTANTS: &str = "javax/swing/text/html/parser/DTDConstants";
pub const DTD: &str = "javax/swing/text/html/parser/DTD";
pub const ELEMENT: &str = "javax/swing/text/html/parser/Element";
pub const ATTR: &str = "javax/swing/text/html/parser/AttributeList";
pub const ENTITY: &str = "javax/swing/text/html/parser/Entity";
pub const MODEL: &str = "javax/swing/text/html/parser/ContentModel";
pub const TAG: &str = "javax/swing/text/html/parser/TagElement";
pub const S: &str = "Ljava/lang/String;";
pub const ELEM: &str = "Ljavax/swing/text/html/parser/Element;";
pub const A: &str = "Ljavax/swing/text/html/parser/AttributeList;";
pub const M: &str = "Ljavax/swing/text/html/parser/ContentModel;";
pub const HASH: &str = "Ljava/util/Hashtable;";
pub const VEC: &str = "Ljava/util/Vector;";
pub const OBJ: &str = "Ljava/lang/Object;";
pub const BITS: &str = "Ljava/util/BitSet;";
pub const TO_STRING: &str = "()Ljava/lang/String;";
pub const ELEM_CTOR: &str = "(Ljava/lang/String;I)V";
pub const ENTITY_CTOR: &str = "(Ljava/lang/String;I[C)V";
pub const ATTR_FACTORY: &str = "(Ljava/lang/String;IILjava/lang/String;Ljava/util/Vector;Ljavax/swing/text/html/parser/AttributeList;)Ljavax/swing/text/html/parser/AttributeList;";
pub const ATTR_CTOR: &str = "(Ljava/lang/String;IILjava/lang/String;Ljava/util/Vector;Ljavax/swing/text/html/parser/AttributeList;)V";
pub const MODEL_CTOR: &str = "(ILjava/lang/Object;Ljavax/swing/text/html/parser/ContentModel;)V";
pub const ELEM_BY_NAME: &str = "(Ljava/lang/String;)Ljavax/swing/text/html/parser/Element;";
pub const DEF: &str = "(Ljava/lang/String;IZZLjavax/swing/text/html/parser/ContentModel;Ljava/util/BitSet;Ljava/util/BitSet;Ljavax/swing/text/html/parser/AttributeList;)Ljavax/swing/text/html/parser/Element;";
pub const DEF_SHORT: &str = "(Ljava/lang/String;IZZLjavax/swing/text/html/parser/ContentModel;[Ljava/lang/String;[Ljava/lang/String;Ljavax/swing/text/html/parser/AttributeList;)Ljavax/swing/text/html/parser/Element;";
pub const ENTITY_BY_NAME: &str = "(Ljava/lang/String;)Ljavax/swing/text/html/parser/Entity;";
pub const ENTITY_DEF: &str = "(Ljava/lang/String;I[C)Ljavax/swing/text/html/parser/Entity;";
pub const CHAR_DEF: &str = "(Ljava/lang/String;II)Ljavax/swing/text/html/parser/Entity;";
pub const CACHED: &str = "Ljavax/swing/text/html/parser/DTD;";
pub const ELEMENTS: [&str; 14] = [
    "pcdata", "html", "meta", "base", "isindex", "head", "body", "applet", "param", "p", "title",
    "style", "link", "script",
];
pub const TYPES: [&str; 19] = [
    "CDATA", "ENTITY", "ENTITIES", "ID", "IDREF", "IDREFS", "NAME", "NAMES", "NMTOKEN", "NMTOKENS",
    "NOTATION", "NUMBER", "NUMBERS", "NUTOKEN", "NUTOKENS", "RCDATA", "EMPTY", "MODEL", "ANY",
];
pub const MODIFIERS: [&str; 5] = ["FIXED", "REQUIRED", "CURRENT", "CONREF", "IMPLIED"];
pub const ENTITIES: [&str; 8] = [
    "PUBLIC", "SDATA", "PI", "STARTTAG", "ENDTAG", "MS", "MD", "SYSTEM",
];
pub const ATTR_FIELDS: [(&str, &str); 6] = [
    ("name", S),
    ("type", "I"),
    ("modifier", "I"),
    ("value", S),
    ("values", VEC),
    ("next", A),
];
pub const ELEM_FIELDS: [(&str, &str); 7] = [
    ("type", "I"),
    ("oStart", "Z"),
    ("oEnd", "Z"),
    ("content", M),
    ("exclusions", BITS),
    ("inclusions", BITS),
    ("atts", A),
];
pub fn binding(n: &str) -> bool {
    matches!(n, CONSTANTS | DTD | ENTITY | ATTR | ELEMENT | TAG | MODEL)
}
fn number(f: &mut Definition, name: &str, value: i32) {
    let index = f.literal(Literal::Integer(value));
    f.declare_field(PUBLIC | STATIC | FINAL, name, "I");
    f.fields.last_mut().unwrap().constant = Some(index);
}
pub fn type_number(class: &str, name: &str) -> i32 {
    let lookup = |keys: &[&str], offset: i32| {
        keys.iter()
            .position(|k| *k == name)
            .map(|i| offset + i as i32)
    };
    match class {
        ATTR => lookup(&TYPES[..15], 1)
            .or_else(|| {
                MODIFIERS
                    .iter()
                    .position(|k| k.to_ascii_lowercase() == name)
                    .map(|i| 1 + i as i32)
            })
            .unwrap_or(1),
        ELEMENT => match name {
            "CDATA" => 1,
            "RCDATA" => 16,
            "EMPTY" => 17,
            "ANY" => 19,
            _ => 0,
        },
        _ => lookup(&ENTITIES, 10).unwrap_or(1),
    }
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if n == CONSTANTS {
        f.access |= ABSTRACT | INTERFACE;
        for (keys, offset) in [
            (TYPES.as_slice(), 1),
            (MODIFIERS.as_slice(), 1),
            (ENTITIES.as_slice(), 10),
        ] {
            for (i, name) in keys.iter().enumerate() {
                number(f, name, i as i32 + offset);
            }
        }
        for (bit, key) in ["GENERAL", "DEFAULT", "PARAMETER"].iter().enumerate() {
            number(f, key, 1 << (bit + 16));
        }
        return;
    }
    if matches!(n, DTD | ENTITY | ELEMENT | ATTR) {
        f.interfaces.push(CONSTANTS.into());
    }
    if matches!(n, ELEMENT | MODEL | ATTR) {
        f.interfaces.push("java/io/Serializable".into());
    }
    if matches!(n, ENTITY | ATTR | ELEMENT | MODEL) {
        f.access |= FINAL;
    }
    if matches!(n, ATTR | ELEMENT | ENTITY) {
        f.declare_method(a | STATIC, "name2type", "(Ljava/lang/String;)I");
        f.declare_method(a, "getType", "()I");
    }
    if matches!(n, DTD | ATTR | ELEMENT | ENTITY) {
        f.declare_method(a, "getName", TO_STRING);
        if n != ATTR {
            f.declare_field(PUBLIC, "name", S);
        }
    }
    if matches!(n, DTD | ATTR | ELEMENT | MODEL) {
        f.declare_method(a, "toString", TO_STRING);
    }
    let methods: &[(&str, &str)] = match n {
        ENTITY => {
            f.declare_field(PUBLIC, "type", "I");
            f.declare_field(PUBLIC, "data", "[C");
            &[
                ("<init>", ENTITY_CTOR),
                ("isParameter", "()Z"),
                ("isGeneral", "()Z"),
                ("getData", "()[C"),
                ("getString", TO_STRING),
            ]
        }
        ATTR => {
            for (key, d) in ATTR_FIELDS {
                f.declare_field(PUBLIC, key, d);
            }
            f.declare_method(a | STATIC, "type2name", "(I)Ljava/lang/String;");
            &[
                ("<init>", "(Ljava/lang/String;)V"),
                ("<init>", ATTR_CTOR),
                ("getModifier", "()I"),
                ("getValues", "()Ljava/util/Enumeration;"),
                ("getValue", TO_STRING),
                ("getNext", "()Ljavax/swing/text/html/parser/AttributeList;"),
            ]
        }
        ELEMENT => {
            for (key, d) in ELEM_FIELDS
                .into_iter()
                .chain([("data", OBJ), ("index", "I")])
            {
                f.declare_field(PUBLIC, key, d);
            }
            f.declare_method(NATIVE, "<init>", ELEM_CTOR);
            &[
                ("getIndex", "()I"),
                ("omitStart", "()Z"),
                ("omitEnd", "()Z"),
                ("isEmpty", "()Z"),
                (
                    "getAttributes",
                    "()Ljavax/swing/text/html/parser/AttributeList;",
                ),
                (
                    "getContent",
                    "()Ljavax/swing/text/html/parser/ContentModel;",
                ),
                (
                    "getAttribute",
                    "(Ljava/lang/String;)Ljavax/swing/text/html/parser/AttributeList;",
                ),
                (
                    "getAttributeByValue",
                    "(Ljava/lang/String;)Ljavax/swing/text/html/parser/AttributeList;",
                ),
            ]
        }
        TAG => {
            for (key, d) in [
                ("elem", ELEM),
                ("htmlTag", html::TAG_TYPE),
                ("fictional", "Z"),
            ] {
                f.declare_field(0, key, d);
            }
            &[
                ("<init>", "(Ljavax/swing/text/html/parser/Element;)V"),
                ("<init>", "(Ljavax/swing/text/html/parser/Element;Z)V"),
                ("breaksFlow", "()Z"),
                ("isPreformatted", "()Z"),
                ("fictional", "()Z"),
                ("getElement", "()Ljavax/swing/text/html/parser/Element;"),
                ("getHTMLTag", "()Ljavax/swing/text/html/HTML$Tag;"),
            ]
        }
        MODEL => {
            for (key, d) in [("type", "I"), ("content", OBJ), ("next", M)] {
                f.declare_field(PUBLIC, key, d);
            }
            &[
                ("<init>", "()V"),
                ("<init>", MODEL_CTOR),
                ("<init>", "(Ljavax/swing/text/html/parser/Element;)V"),
                ("<init>", "(ILjavax/swing/text/html/parser/ContentModel;)V"),
                ("empty", "()Z"),
                ("first", "(Ljava/lang/Object;)Z"),
                ("first", "()Ljavax/swing/text/html/parser/Element;"),
                ("getElements", "(Ljava/util/Vector;)V"),
            ]
        }
        _ => {
            number(f, "FILE_VERSION", 1);
            f.declare_method(FINAL | NATIVE, "readNames", "(I)[Ljava/lang/String;");
            f.declare_method(FINAL | NATIVE, "readVector", "()Ljava/util/Vector;");
            f.declare_method(FINAL | NATIVE, "readAttribute", ATTR_FACTORY);
            for (key, d) in [
                ("elements", VEC),
                ("elementHash", HASH),
                ("entityHash", HASH),
            ] {
                f.declare_field(PUBLIC, key, d);
            }
            for (i, key) in ELEMENTS.iter().enumerate() {
                f.declare_field(FINAL | if i < 11 { PUBLIC } else { 0 }, key, ELEM);
            }
            f.declare_field(PRIVATE | STATIC, "cache", HASH);
            f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
            f.declare_method(
                a | STATIC,
                "getDTD",
                "(Ljava/lang/String;)Ljavax/swing/text/html/parser/DTD;",
            );
            f.declare_method(
                a | STATIC,
                "putDTDHash",
                "(Ljava/lang/String;Ljavax/swing/text/html/parser/DTD;)V",
            );
            for (key, d) in [
                ("<init>", "(Ljava/lang/String;)V"),
                (
                    "defEntity",
                    "(Ljava/lang/String;ILjava/lang/String;)Ljavax/swing/text/html/parser/Entity;",
                ),
                ("defElement", DEF_SHORT),
                (
                    "defAttributeList",
                    "(Ljava/lang/String;IILjava/lang/String;Ljava/lang/String;Ljavax/swing/text/html/parser/AttributeList;)Ljavax/swing/text/html/parser/AttributeList;",
                ),
                (
                    "defContentModel",
                    "(ILjava/lang/Object;Ljavax/swing/text/html/parser/ContentModel;)Ljavax/swing/text/html/parser/ContentModel;",
                ),
            ] {
                f.declare_method(p, key, d);
            }
            &[
                ("getElement", ELEM_BY_NAME),
                ("getElement", "(I)Ljavax/swing/text/html/parser/Element;"),
                ("getEntity", ENTITY_BY_NAME),
                ("getEntity", "(I)Ljavax/swing/text/html/parser/Entity;"),
                ("defineEntity", ENTITY_DEF),
                ("defEntity", CHAR_DEF),
                ("defineElement", DEF),
                (
                    "defineAttributes",
                    "(Ljava/lang/String;Ljavax/swing/text/html/parser/AttributeList;)V",
                ),
                ("read", "(Ljava/io/DataInputStream;)V"),
            ]
        }
    };
    for &(key, d) in methods {
        f.declare_method(a, key, d);
    }
}
