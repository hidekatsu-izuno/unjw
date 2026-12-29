//! Component bound properties use the same listener lists and event snapshots
//! as java.beans.PropertyChangeSupport. Allocate support on first registration.
use super::*;
use crate::wasm::bytecode::collections;
use W::*;

const SUPPORT: Builtin = Builtin::Beans(beans::Class::PropertyChangeSupport);
pub(super) const SLOT: u32 = 70;
pub(super) const LOCALE: u32 = 85;
pub(super) const GET_LOCALE: &str = "()Ljava/util/Locale;";

pub(super) fn default_locale<R: Read + Seek>(class: u32, l: &mut Linker<R>) -> Result<W<'static>> {
    let locale = Builtin::Collections(collections::Class::Locale);
    Ok(Call(static_call(
        class,
        locale,
        "getDefault",
        GET_LOCALE,
        l,
    )?))
}
pub(super) const OBJECT: &str = "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V";
pub(super) const BOOL: &str = "(Ljava/lang/String;ZZ)V";
const E: BlockType = BlockType::Empty;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Name(bool),
    Locale(bool),
    Edit(bool, bool),
    List(bool),
    Fire(Option<Primitive>),
    Set(u32, &'static str),
}

impl Op {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let support = if class
            == l.classes
                .load_builtin(Builtin::Desktop(KeyboardFocusManager))
        {
            9
        } else if class == l.classes.load_builtin(Builtin::Desktop(Toolkit)) {
            2
        } else {
            SLOT
        };
        let (name, desc, args) = match self {
            Self::Locale(window) => {
                field(class, LOCALE, 0, c);
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(1),
                    Return,
                    End,
                ]);
                if !window {
                    field(class, PARENT, 0, c);
                    c.extend([
                        LocalTee(1),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(1),
                        Call(virtual_call(COMPONENT, "getLocale", GET_LOCALE, l)?),
                        Return,
                        End,
                    ]);
                    // A browser applet has a viewport host outside the component tree.
                    let applet = l.classes.load_builtin(APPLET);
                    c.extend([
                        LocalGet(0),
                        RefTestNonNull(HeapType::Concrete(applet)),
                        I32Eqz,
                        If(E),
                    ]);
                    exceptions::throw_new_with_message(
                        l.exception(Builtin::Desktop(IllegalComponentStateException)),
                        literal(
                            "This component must have a parent in order to determine its locale",
                            l,
                        ),
                        c,
                    );
                    c.push(End);
                }
                c.push(default_locale(class, l)?);
                return Ok(vec![PAYLOAD]);
            }
            Self::Name(menu) => {
                name_of(class, menu, l, c)?;
                return Ok(vec![]);
            }
            Self::Edit(add, named) => (
                if add {
                    "addPropertyChangeListener"
                } else {
                    "removePropertyChangeListener"
                },
                if named {
                    "(Ljava/lang/String;Ljava/beans/PropertyChangeListener;)V"
                } else {
                    "(Ljava/beans/PropertyChangeListener;)V"
                },
                if named { 2 } else { 1 },
            ),
            Self::List(named) => (
                "getPropertyChangeListeners",
                if named {
                    "(Ljava/lang/String;)[Ljava/beans/PropertyChangeListener;"
                } else {
                    "()[Ljava/beans/PropertyChangeListener;"
                },
                u32::from(named),
            ),
            Self::Fire(primitive) => {
                field(class, support, 0, c);
                c.extend([RefIsNull, If(E), Return, End]);
                if let Some(p) = primitive {
                    let eq = match p {
                        Primitive::Long => I64Eq,
                        Primitive::Float => F32Eq,
                        Primitive::Double => F64Eq,
                        _ => I32Eq,
                    };
                    c.extend([LocalGet(2), LocalGet(3), eq, If(E), Return, End]);
                }
                field(class, support, 0, c);
                c.push(LocalGet(1));
                let boxed = if let Some(p) = primitive {
                    Some(static_call(
                        class,
                        Builtin::Wrapper(p),
                        "valueOf",
                        &format!("({})L{};", p.descriptor(), p.wrapper()),
                        l,
                    )?)
                } else {
                    None
                };
                for local in [2, 3] {
                    c.push(LocalGet(local));
                    if let Some(call) = boxed {
                        c.push(Call(call));
                    }
                }
                c.push(Call(virtual_call(
                    SUPPORT,
                    "firePropertyChange",
                    OBJECT,
                    l,
                )?));
                return Ok(vec![]);
            }
            Self::Set(slot, name) => {
                if slot == style::BG {
                    // An explicit null requests inheritance even while read-only.
                    let text = l.classes.load_builtin(Builtin::Desktop(TextComponent));
                    c.extend([LocalGet(0), RefTestNonNull(HeapType::Concrete(text)), If(E)]);
                    put(text, 0, editor::BACKGROUND_SET, I32Const(1), c);
                    c.push(End);
                }
                if slot == NAME {
                    put(class, 0, NAME_SET, I32Const(1), c);
                    if class == l.classes.load_builtin(MENU) {
                        put(class, 0, NAME, LocalGet(1), c);
                        return Ok(vec![]);
                    }
                }
                if slot == TEXT && class == l.classes.load_builtin(Builtin::Desktop(Frame)) {
                    c.extend([
                        LocalGet(1),
                        RefIsNull,
                        If(E),
                        literal("", l),
                        LocalSet(1),
                        End,
                    ]);
                }
                if matches!(slot, focus::ROOT | focus::PROVIDER | focus::POLICY)
                    && let Some(d) = l.browser
                {
                    c.extend([I32Const(1), GlobalSet(d.track_focus)]);
                }
                let desc = if matches!(slot, focus::ROOT | focus::PROVIDER | window::FOCUSABLE) {
                    BOOL
                } else {
                    OBJECT
                };
                if slot == window::FOCUSABLE {
                    field(class, slot, 0, c);
                    c.extend([LocalGet(1), I32Eq, If(E), Return, End]);
                }
                c.extend([LocalGet(0), literal(name, l)]);
                field(class, slot, 0, c);
                put(class, 0, slot, LocalGet(1), c);
                c.extend([
                    LocalGet(1),
                    Call(virtual_call_from(
                        class,
                        COMPONENT,
                        "firePropertyChange",
                        desc,
                        l,
                    )?),
                ]);
                if slot == window::FOCUSABLE {
                    // A property listener can re-enable the window or request
                    // focus elsewhere before the setter returns.
                    field(class, slot, 0, c);
                    c.extend([I32Eqz, If(E)]);
                    window::release_focus(false, 2, l, c)?;
                    c.push(End);
                    return Ok(vec![PAYLOAD; 2]);
                }
                if matches!(slot, LOCALE | FONT | ORIENTATION) {
                    validation::if_valid(0, l, c)?;
                }
                return Ok(vec![]);
            }
        };
        field(class, support, 0, c);
        c.extend([RefIsNull, If(E)]);
        let mut locals = vec![];
        match self {
            Self::Edit(true, _) => {
                let (ty, init) =
                    collections::constructor(class, SUPPORT, "(Ljava/lang/Object;)V", l)?;
                locals.push(PAYLOAD);
                c.extend([
                    StructNewDefault(ty),
                    LocalTee(args + 1),
                    LocalGet(0),
                    Call(init),
                ]);
                put(class, 0, support, LocalGet(args + 1), c);
            }
            Self::List(_) => c.extend([
                I32Const(0),
                ArrayNewDefault(l.classes.load("[Ljava/beans/PropertyChangeListener;")?),
                Return,
            ]),
            _ => c.push(Return),
        }
        c.push(End);
        field(class, support, 0, c);
        for arg in 1..=args {
            c.push(LocalGet(arg));
        }
        c.push(Call(virtual_call(SUPPORT, name, desc, l)?));
        Ok(locals)
    }
}

// getName assigns a number only on demand. Test subclasses before bases
// so a PopupMenu does not consume a Menu or MenuItem number.
fn name_of<R: Read + Seek>(
    class: u32,
    menu: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, NAME_SET, 0, c);
    c.push(I32Eqz);
    field(class, NAME, 0, c);
    c.extend([RefIsNull, I32And, If(E), Block(E)]);
    let number = static_call(
        class,
        Builtin::String,
        "valueOf",
        "(I)Ljava/lang/String;",
        l,
    )?;
    let kinds: &[(Class, &str)] = if menu {
        &[
            (PopupMenu, "popup"),
            (Menu, "menu"),
            (CheckboxMenuItem, "chkmenuitem"),
            (MenuItem, "menuitem"),
            (MenuBar, "menubar"),
        ]
    } else {
        &[
            (Frame, "frame"),
            (Dialog, "dialog"),
            (Window, "win"),
            (Canvas, "canvas"),
            (Button, "button"),
            (Label, "label"),
            (Checkbox, "checkbox"),
            (Choice, "choice"),
            (AwtList, "list"),
            (Scrollbar, "scrollbar"),
            (ScrollPane, "scrollpane"),
            (TextField, "textfield"),
            (TextArea, "text"),
        ]
    };
    let panel = (!menu).then_some((Builtin::Beans(beans::Class::Panel), "panel"));
    for (kind, prefix) in kinds
        .iter()
        .map(|&(k, p)| (Builtin::Desktop(k), p))
        .chain(panel)
    {
        let ty = l.classes.load_builtin(kind);
        // Class IDs differ between linked images. Key the lazy counter by
        // the declaring AWT class, including when getName runs on a subclass.
        let counter =
            l.builtin_global(&format!("{}/componentNameCounter", kind.name()), Value::Int);
        c.extend([
            LocalGet(0),
            RefTestNonNull(HeapType::Concrete(ty)),
            If(E),
            LocalGet(0),
            cast(class),
            literal(prefix, l),
            GlobalGet(counter),
            Call(number),
            Call(l.concatenate_strings(2)),
            store(class, NAME),
            GlobalGet(counter),
            I32Const(1),
            I32Add,
            GlobalSet(counter),
            Br(1),
            End,
        ]);
    }
    c.extend([End, End]);
    field(class, NAME, 0, c);
    Ok(())
}
