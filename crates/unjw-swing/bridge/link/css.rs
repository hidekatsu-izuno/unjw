//! Guest CSS symbols are singletons. The native parser returns their names;
//! updates always pass through the application's MutableAttributeSet.
mod box_painter;
mod conversion;
mod import;
pub(super) mod inline;
mod list_painter;
mod selector;
mod translate;
mod view;
use super::*;
use unjw_swing::{
    api::{attributes as attr, css as spec, style_context as ctx},
    text::html::css::guest,
};
const E: BlockType = BlockType::Empty;
const STR: &str = "java/lang/String";
const V: &str = "java/util/Vector";
const VT: &str = "Ljava/util/Vector;";
const OBJ: &str = "java/lang/Object";
fn symbol<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    t: &str,
    key: &str,
) -> Result<u32> {
    let desc = if t == spec::KEY {
        spec::KEY_TYPE
    } else {
        spec::VALUE_TYPE
    };
    Ok(l.field(
        class,
        m,
        &FieldRef {
            class: t.into(),
            name: spec::member(key),
            descriptor: desc.into(),
        },
        true,
        m.name == "<clinit>",
    )?
    .index)
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut locals = vec![];
    let mut c = vec![];
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if spec::conversion::binding(n) || n == spec::SHEET && spec::conversion::operation(k) {
        return conversion::bind(l, class, m);
    }
    if k == "importStyleSheet" {
        return import::bind(l, class);
    }
    if k == "getListPainter" || n == spec::list_painter::LIST {
        return list_painter::bind(l, class, m);
    }
    if k == "getViewAttributes" || n == spec::view::SET {
        return view::bind(l, class, m);
    }
    if k == "translateHTMLToCSS" {
        return translate::bind(l, class);
    }
    if n == spec::box_painter::BOX || k == "getBoxPainter" {
        return box_painter::bind(l, class, m);
    }
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put {($key:expr,$ty:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,n,$key,$ty)?)])}}
    macro_rules! call {
        ($t:expr,$key:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $key, $d),
                    matches!($t, attr::ATTR | attr::MUT),
                )?
                .0,
            )
        };
    }
    macro_rules! stat {
        ($t:expr,$key:expr,$d:expr) => {
            Call(l.call(class, &method($t, $key, $d), false)?)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! new {($t:expr,$sig:expr,$i:expr $(,$a:expr)*)=>{{
let id=l.allocate(class,$t)?;let init=l.construct(class,&method($t,"<init>",$sig),id,id)?.context("stylesheet constructor")?;
c.extend([l.new_object(id),LocalTee($i),$($a,)*Call(init)]);
}}}
    macro_rules! chars {
        () => {
            c.extend([
                call!(STR, "toCharArray", "()[C"),
                cast(l.classes.load("[C")?),
            ])
        };
    }
    macro_rules! parse {
        ($mode:expr,$target:expr) => {{
            chars!();
            c.extend([
                I32Const($mode),
                LocalGet($target),
                RefFunc(l.call(
                    class,
                    &method(STR, "valueOf", "([C)Ljava/lang/String;"),
                    false,
                )?),
                RefFunc(l.call(
                    class,
                    &method(spec::CSS, "getAttribute", spec::GET_KEY),
                    false,
                )?),
                RefFunc(
                    l.virtual_call(class, &method(attr::MUT, "addAttribute", attr::ADD), true)?
                        .0,
                ),
                Call(l.import(Import::SwingCssParse)),
            ]);
        }};
    }
    macro_rules! number {
        ($mode:expr) => {{
            chars!();
            c.push(I32Const($mode));
            get!("baseSize", "I");
            c.extend([
                F32Const(0f32.into()),
                Call(l.import(Import::SwingCssNumber)),
            ]);
        }};
    }
    macro_rules! property {
        ($key:expr,$fallback:expr) => {{
            let id = l.classes.load(spec::KEY)?;
            c.extend([
                LocalGet(1),
                Call(l.initialize(id)),
                GlobalGet(symbol(l, class, m, spec::KEY, $key)?),
                call!(attr::ATTR, "getAttribute", attr::GET),
                LocalTee(2),
                RefIsNull,
                If(E),
                $fallback,
                LocalSet(2),
                Else,
                LocalGet(2),
                call!(OBJ, "toString", spec::GET_TEXT),
                LocalSet(2),
                End,
                LocalGet(2),
            ]);
        }};
    }
    if !matches!(
        k,
        "<clinit>" | "getAttribute" | "getAllAttributeKeys" | "getValue" | "getIndexOfSize"
    ) {
        nonnull(0, l, &mut c);
    }
    match k {
        "<clinit>" | "getAttribute" | "getAllAttributeKeys" | "getValue" => {
            let t = if n == spec::VALUE || k == "getValue" {
                spec::VALUE
            } else {
                spec::KEY
            };
            let id = l.classes.load(t)?;
            let mut symbols = spec::KEYS.to_vec();
            if t == spec::VALUE {
                symbols = spec::VALUES.iter().map(|&s| (s, "", false)).collect();
            }
            if k == "<clinit>" {
                let context = l.classes.load(unjw_swing::api::style_context::CONTEXT)?;
                c.push(Call(l.initialize(context)));
                l.allocate(class, t)?;
                locals.push(PAYLOAD);
            } else {
                c.push(Call(l.initialize(id)));
            }
            for &(key, initial, inherit) in &symbols {
                let idx = symbol(l, class, m, t, key)?;
                match k {
                    "<clinit>" => {
                        c.extend([l.new_object(id), LocalSet(0)]);
                        put!("name", spec::STRING, lit!(key));
                        if inherit {
                            put!("inherited", "Z", I32Const(1));
                        }
                        if !initial.is_empty() {
                            put!("defaultValue", spec::STRING, lit!(initial));
                        }
                        c.extend([LocalGet(0), GlobalSet(idx)]);
                        c.extend([
                            LocalGet(0),
                            Call(l.call(
                                class,
                                &method(
                                    unjw_swing::api::style_context::CONTEXT,
                                    "registerStaticAttributeKey",
                                    unjw_swing::api::style_io::REGISTER,
                                ),
                                false,
                            )?),
                        ]);
                    }
                    "getAllAttributeKeys" => c.push(GlobalGet(idx)),
                    _ => c.extend([
                        lit!(key),
                        LocalGet(0),
                        call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                        If(E),
                        GlobalGet(idx),
                        Return,
                        End,
                    ]),
                }
            }
            match k {
                "<clinit>" => (),
                "getAllAttributeKeys" => c.push(ArrayNewFixed {
                    array_type_index: l.classes.load(spec::KEYS_TYPE)?,
                    array_size: symbols.len() as u32,
                }),
                _ => c.push(RefNull(NULL_REF)),
            }
        }
        "toString" => get!("name", spec::STRING),
        "getDefaultValue" => get!("defaultValue", spec::STRING),
        "isInherited" => get!("inherited", "Z"),
        "<init>" if n == spec::CSS => (),
        "<init>" => {
            let id = l.classes.load(ctx::CONTEXT)?;
            let ctor = l
                .construct(class, &method(ctx::CONTEXT, "<init>", "()V"), id, class)?
                .context("style context parent")?;
            c.extend([LocalGet(0), Call(ctor)]);
            locals.push(PAYLOAD);
            new!(V, "()V", 1);
            put!("linked", VT, LocalGet(1));
            new!(V, "()V", 1);
            put!("selectors", VT, LocalGet(1));
            put!("baseSize", "I", I32Const(4));
            put!("rules", spec::STRING, lit!(""));
        }
        "setBase" => put!("base", spec::URL, LocalGet(1)),
        "getBase" => get!("base", spec::URL),
        "addRule" => {
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(0),
                cast(class),
            ]);
            get!("rules", spec::STRING);
            let concat = call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;");
            c.extend([
                lit!(" "),
                concat.clone(),
                LocalGet(1),
                concat,
                store(class, slot(l, class, m, n, "rules", spec::STRING)?),
            ]);
        }
        "removeStyle" => {
            c.extend([LocalGet(0), cast(class)]);
            get!("rules", spec::STRING);
            chars!();
            c.push(LocalGet(1));
            chars!();
            c.extend([
                I32Const(guest::format::REMOVE_SELECTOR),
                I32Const(0),
                Call(l.import(Import::SwingCssFormat)),
                stat!(STR, "valueOf", "([C)Ljava/lang/String;"),
                store(class, slot(l, class, m, n, "rules", spec::STRING)?),
            ]);
        }
        "getDeclaration" => {
            locals.push(PAYLOAD);
            new!(attr::SIMPLE, "()V", 2);
            c.extend([LocalGet(1), RefIsNull, I32Eqz, If(E), LocalGet(1)]);
            chars!();
            c.push(lit!(""));
            parse!(guest::DECLARATION, 2);
            c.extend([Drop, End, LocalGet(2)]);
        }
        "getRule" if d == spec::RULE_ELEMENT => return selector::bind(l, class, m),
        "getRule" => {
            locals.extend([PAYLOAD, ValType::I32]);
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(0),
                LocalGet(1),
                call!(ctx::CONTEXT, "getStyle", ctx::GET_STYLE),
                LocalSet(2),
            ]);
            get!("resolving", "Z");
            c.extend([If(E), LocalGet(2), Return, End]);
            put!("resolving", "Z", I32Const(1));
            c.extend([
                LocalGet(2),
                RefIsNull,
                If(E),
                LocalGet(0),
                LocalGet(1),
                RefNull(NULL_REF),
                call!(ctx::CONTEXT, "addStyle", ctx::ADD_STYLE),
                LocalSet(2),
            ]);
            get!("selectors", VT);
            c.extend([
                LocalGet(1),
                call!(V, "addElement", "(Ljava/lang/Object;)V"),
                Else,
                LocalGet(2),
                LocalGet(2),
                call!(attr::MUT, "removeAttributes", attr::ALL),
                LocalGet(2),
            ]);
            let style = l.classes.load(attr::STYLE)?;
            let name = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: attr::STYLE.into(),
                        name: "NameAttribute".into(),
                        descriptor: attr::VALUE.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([
                Call(l.initialize(style)),
                GlobalGet(name),
                LocalGet(1),
                call!(attr::MUT, "addAttribute", attr::ADD),
                End,
            ]);
            // Resolve oldest linked sheets first. Local declarations override
            // all linked declarations regardless of their specificity.
            get!("linked", VT);
            c.extend([
                call!(V, "size", "()I"),
                LocalSet(3),
                Block(E),
                Loop(E),
                LocalGet(3),
                I32Eqz,
                BrIf(1),
                LocalGet(2),
            ]);
            get!("linked", VT);
            c.extend([
                LocalGet(3),
                I32Const(1),
                I32Sub,
                LocalTee(3),
                call!(V, "elementAt", "(I)Ljava/lang/Object;"),
                LocalGet(1),
                call!(n, "getRule", ctx::GET_STYLE),
                call!(attr::MUT, "addAttributes", attr::ALL),
                Br(0),
                End,
                End,
            ]);
            get!("rules", spec::STRING);
            chars!();
            c.push(LocalGet(1));
            parse!(guest::RULE, 2);
            put!("resolving", "Z", I32Const(0));
            c.extend([Drop, LocalGet(2)]);
        }
        "addCSSAttribute" | "addCSSAttributeFromHTML" => {
            c.extend([LocalGet(2), call!(OBJ, "toString", spec::GET_TEXT)]);
            chars!();
            c.push(LocalGet(3));
            if k == "addCSSAttribute" {
                parse!(guest::PROPERTY, 1);
                c.push(Drop);
            } else {
                parse!(guest::HTML_PROPERTY, 1);
                c.extend([I32Eqz, I32Eqz]);
            }
        }
        "getIndexOfSize" => {
            c.push(lit!(""));
            chars!();
            c.extend([
                I32Const(guest::INDEX),
                I32Const(4),
                LocalGet(0),
                Call(l.import(Import::SwingCssNumber)),
            ]);
        }
        "setBaseFontSize" if d == "(I)V" => put!(
            "baseSize",
            "I",
            I32Const(0),
            I32Const(7),
            LocalGet(1),
            stat!("java/lang/Math", "min", "(II)I"),
            stat!("java/lang/Math", "max", "(II)I")
        ),
        "setBaseFontSize" => {
            locals.push(ValType::I32);
            c.extend([LocalGet(1), RefIsNull, If(E), Return, End, LocalGet(1)]);
            number!(guest::BASE);
            c.extend([LocalTee(2), I32Const(i32::MIN), I32Ne, If(E)]);
            put!("baseSize", "I", LocalGet(2));
            c.extend([
                Else,
                LocalGet(1),
                stat!("java/lang/Integer", "parseInt", "(Ljava/lang/String;)I"),
                Drop,
                End,
            ]);
        }
        "getPointSize" => {
            if d == "(I)F" {
                c.extend([
                    LocalGet(1),
                    I32Const(1),
                    stat!("java/lang/Math", "max", "(II)I"),
                    stat!(STR, "valueOf", "(I)Ljava/lang/String;"),
                ]);
            } else {
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    If(E),
                    F32Const(0f32.into()),
                    Return,
                    End,
                    LocalGet(1),
                ]);
            }
            number!(guest::SIZE);
            if d != "(I)F" {
                locals.push(ValType::I32);
                c.extend([
                    LocalTee(2),
                    I32Const(i32::MIN),
                    I32Eq,
                    If(E),
                    LocalGet(1),
                    stat!("java/lang/Integer", "parseInt", "(Ljava/lang/String;)I"),
                    Drop,
                    End,
                    LocalGet(2),
                ]);
            }
            c.push(F32ConvertI32S);
        }
        "stringToColor" => {
            locals.extend([ValType::I32, PAYLOAD]);
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
            ]);
            number!(guest::COLOR);
            c.extend([LocalTee(2), I32Eqz, If(E), LocalGet(1)]);
            number!(guest::VALID_COLOR);
            c.extend([I32Eqz, If(E), RefNull(NULL_REF), Return, End, End]);
            new!("java/awt/Color", "(IZ)V", 3, LocalGet(2), I32Const(1));
            c.push(LocalGet(3));
        }
        "getForeground" | "getBackground" => {
            locals.push(PAYLOAD);
            c.push(LocalGet(0));
            if k == "getForeground" {
                property!("color", lit!("black"));
            } else {
                property!("background-color", RefNull(NULL_REF));
            }
            c.push(call!(n, "stringToColor", spec::GET_COLOR));
            if k == "getForeground" {
                c.extend([
                    LocalTee(2),
                    RefIsNull,
                    If(E),
                    LocalGet(0),
                    lit!("black"),
                    call!(n, "stringToColor", spec::GET_COLOR),
                    Return,
                    End,
                    LocalGet(2),
                ]);
            }
        }
        "getFont" => {
            locals.push(PAYLOAD);
            c.push(LocalGet(0));
            property!("font-family", lit!("SansSerif"));
            property!("font-weight", lit!("normal"));
            number!(guest::WEIGHT);
            property!("font-style", lit!("normal"));
            c.extend([
                lit!("italic"),
                call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                I32Const(1),
                I32Shl,
                I32Or,
            ]);
            property!("font-size", lit!("12pt"));
            number!(guest::FONT_SIZE);
            c.push(call!(ctx::CONTEXT, "getFont", ctx::FONT_GET));
        }
        "addStyleSheet" => {
            get!("linked", VT);
            c.extend([
                LocalGet(1),
                call!(V, "contains", "(Ljava/lang/Object;)Z"),
                I32Eqz,
                If(E),
            ]);
            get!("linked", VT);
            c.extend([
                LocalGet(1),
                I32Const(0),
                call!(V, "insertElementAt", "(Ljava/lang/Object;I)V"),
                End,
            ]);
        }
        "removeStyleSheet" => {
            get!("linked", VT);
            c.extend([
                LocalGet(1),
                call!(V, "removeElement", "(Ljava/lang/Object;)Z"),
                Drop,
            ]);
        }
        "getStyleSheets" => {
            locals.extend([ValType::I32, PAYLOAD]);
            get!("linked", VT);
            let arr = l.classes.load(spec::SHEETS)?;
            c.extend([
                call!(V, "size", "()I"),
                LocalTee(1),
                I32Eqz,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                l.new_array(arr),
                LocalSet(2),
            ]);
            get!("linked", VT);
            c.extend([
                LocalGet(2),
                call!(V, "copyInto", "([Ljava/lang/Object;)V"),
                LocalGet(2),
            ]);
        }
        "loadRules" => {
            let b = "java/lang/StringBuilder";
            locals.extend([PAYLOAD, ValType::I32]);
            new!(b, "()V", 3);
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(1),
                call!("java/io/Reader", "read", "()I"),
                LocalTee(4),
                I32Const(-1),
                I32Eq,
                BrIf(1),
                LocalGet(3),
                LocalGet(4),
                call!(b, "append", "(C)Ljava/lang/StringBuilder;"),
                Drop,
                Br(0),
                End,
                End,
                LocalGet(0),
                LocalGet(3),
                call!(b, "toString", spec::GET_TEXT),
                call!(n, "addRule", spec::ARG),
            ]);
        }
        _ => bail!("unknown CSS method {m:?}"),
    }
    // Rules returned before a modification retain their identity.
    if matches!(
        k,
        "addRule" | "removeStyle" | "addStyleSheet" | "removeStyleSheet"
    ) {
        locals.push(ValType::I32);
        get!("selectors", VT);
        c.extend([
            call!(V, "size", "()I"),
            LocalSet(2),
            Block(E),
            Loop(E),
            LocalGet(2),
            I32Eqz,
            BrIf(1),
            LocalGet(0),
        ]);
        get!("selectors", VT);
        c.extend([
            LocalGet(2),
            I32Const(1),
            I32Sub,
            LocalTee(2),
            call!(V, "elementAt", "(I)Ljava/lang/Object;"),
            call!(n, "getRule", ctx::GET_STYLE),
            Drop,
            Br(0),
            End,
            End,
        ]);
    }
    if k == "removeStyle" {
        c.extend([
            LocalGet(0),
            LocalGet(1),
            Call(l.special_call(class, &method(ctx::CONTEXT, k, d), false)?.0),
        ]);
        get!("selectors", VT);
        c.extend([
            LocalGet(1),
            call!(V, "removeElement", "(Ljava/lang/Object;)Z"),
            Drop,
        ]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
