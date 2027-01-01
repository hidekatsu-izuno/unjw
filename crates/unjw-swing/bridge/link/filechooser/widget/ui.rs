//! Headless delegate state. The chooser owns its filesystem view and the
//! delegate supplies the accept-all filter and view used as fallbacks.
use super::*;
mod actions;
mod defaults;
const OWNER: &str = "Ljavax/swing/plaf/basic/BasicFileChooserUI;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let owner = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if unjw_swing::api::filechooser::widget::actions::binding(owner)
        || (owner == BASIC
            && (d == unjw_swing::api::filechooser::widget::actions::GET_ACTION
                || matches!(k, "resetGlobFilter" | "applyGlobFilter")))
    {
        return actions::bind(l, class, m);
    }
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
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
        ($text:expr) => {
            Call(
                l.string_literal(&$text.encode_utf16().collect::<Vec<_>>())
                    .1,
            )
        };
    }
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, owner, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$ty:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $key, $ty)?),
            ])
        };
    }
    macro_rules! init {
        ($ty:expr,$d:expr,$i:expr,$arg:expr) => {{
            let ty = l.allocate(class, $ty)?;
            let ctor = l
                .construct(class, &method($ty, "<init>", $d), ty, ty)?
                .context("file chooser UI dependency")?;
            c.extend([l.new_object(ty), LocalTee($i), $arg, Call(ctor)]);
        }};
    }
    macro_rules! lookup {
        ($name:expr,$fallback:expr,$id:expr) => {
            c.extend([
                lit!($name),
                stat!(
                    laf::MANAGER,
                    "getString",
                    "(Ljava/lang/Object;)Ljava/lang/String;"
                ),
                LocalTee($id),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                lit!($fallback),
                Else,
                LocalGet($id),
                End,
            ])
        };
    }
    macro_rules! system {
        () => {{
            get!("this$0", OWNER);
            c.extend([
                call!(BASIC, "getFileChooser", "()Ljavax/swing/JFileChooser;"),
                call!(CHOOSER, "getFileSystemView", GET_FS),
            ]);
        }};
    }
    match (owner, k) {
        (_, "createUI") => {
            locals.push(PAYLOAD);
            init!(
                if owner == SYNTH { SYNTH_IMPL } else { owner },
                CHOOSER_ARG,
                1,
                LocalGet(0)
            );
            c.push(LocalGet(1));
        }
        (_, "<init>") => {
            let parent = match owner {
                BASIC => UI,
                ALL => FILTER,
                BASIC_VIEW => VIEW,
                SYNTH_IMPL => SYNTH,
                _ => BASIC,
            };
            let ty = l.classes.load(parent)?;
            let passes = matches!(owner, METAL | SYNTH | SYNTH_IMPL) && d == CHOOSER_ARG;
            let ctor = l
                .construct(
                    class,
                    &method(parent, "<init>", if passes { CHOOSER_ARG } else { "()V" }),
                    ty,
                    class,
                )?
                .context("file chooser UI parent")?;
            c.push(LocalGet(0));
            if passes {
                c.push(LocalGet(1));
            }
            c.push(Call(ctor));
            if owner == BASIC {
                let i = if d == CHOOSER_ARG { 2 } else { 1 };
                locals.push(PAYLOAD);
                init!(ALL, UI_ARG, i, LocalGet(0));
                put!("acceptAllFileFilter", FILTER_TYPE, LocalGet(i));
                init!(BASIC_VIEW, UI_ARG, i, LocalGet(0));
                put!("fileView", VIEW_TYPE, LocalGet(i));
            } else if owner == BASIC_VIEW {
                put!("this$0", OWNER, LocalGet(1));
                let map = l.allocate(class, "java/util/Hashtable")?;
                let ctor = l
                    .construct(
                        class,
                        &method("java/util/Hashtable", "<init>", "()V"),
                        map,
                        map,
                    )?
                    .context("file view cache")?;
                locals.push(PAYLOAD);
                c.extend([l.new_object(map), LocalTee(2), Call(ctor)]);
                put!("iconCache", "Ljava/util/Hashtable;", LocalGet(2));
            }
        }
        (ALL, "accept") => c.push(I32Const(1)),
        (ALL, "getDescription") => {
            locals.push(PAYLOAD);
            lookup!("FileChooser.acceptAllFileFilterText", "All Files", 1);
        }
        (BASIC_VIEW, "getName") => {
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            system!();
            c.extend([
                LocalGet(1),
                call!(SYSTEM, "getSystemDisplayName", FILE_TEXT),
            ]);
        }
        (BASIC_VIEW, "getDescription") => c.extend([LocalGet(1), call!(FILE, "getName", GET_TEXT)]),
        (BASIC, "getFileChooser") => get!("chooser", CHOOSER_TYPE),
        (BASIC, "getFileView") => get!("fileView", VIEW_TYPE),
        (BASIC, "getAcceptAllFileFilter") => get!("acceptAllFileFilter", FILTER_TYPE),
        (BASIC, "ensureFileIsVisible" | "rescanCurrentDirectory") => {}
        (METAL | SYNTH_IMPL, "rescanCurrentDirectory") => {
            use unjw_swing::api::filechooser::widget::directory as dir;
            c.extend([
                LocalGet(0),
                call!(BASIC, "getModel", dir::GET_MODEL),
                call!(dir::MODEL, "validateFileCache", "()V"),
            ]);
        }
        _ => return defaults::bind(l, class, m),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
