//! Menu paths are immutable snapshots. Moving to a sibling replaces the
//! suffix after its parent without mutating the selection manager's array.
use super::*;
use unjw_swing::api::menu::{KEY, MOUSE_BASE as MOUSE};
fn copy<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
    src: u32,
    len: u32,
    dst: u32,
    extra: i32,
) -> Result<()> {
    let arr = l.classes.load(MENU_PATH)?;
    c.extend([
        LocalGet(len),
        I32Const(extra),
        I32Add,
        l.new_array(arr),
        LocalTee(dst),
        cast(arr),
        I32Const(0),
        LocalGet(src),
        cast(arr),
        I32Const(0),
        LocalGet(len),
        W::ArrayCopy {
            array_type_index_dst: arr,
            array_type_index_src: arr,
        },
    ]);
    Ok(())
}
pub(super) fn append<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
    src: u32,
    len: u32,
    value: u32,
    dst: u32,
) -> Result<()> {
    let arr = l.classes.load(MENU_PATH)?;
    copy(l, c, src, len, dst, 1)?;
    c.extend([
        LocalGet(dst),
        cast(arr),
        LocalGet(len),
        LocalGet(value),
        ArraySet(arr),
    ]);
    global(l, class, c)?;
    c.extend([
        LocalGet(dst),
        Call(
            l.virtual_call(class, &method(MENUS, "setSelectedPath", SET_MENU), false)?
                .0,
        ),
    ]);
    Ok(())
}
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    let arr = l.classes.load(MENU_PATH)?;
    let base = l.classes.load(BASE)?;
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == ELEMENT)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! item {
        ($i:expr) => {
            field(
                base,
                read_slot(l, class, m, BASE, "menuItem", ui::ITEM)?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! owner {
        () => {
            field(
                class,
                read_slot(l, class, m, n, "owner", ui::outer(n))?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! inside{($i:expr,$e:expr)=>{{
   for (index,(key,size)) in [("getX","getWidth"),("getY","getHeight")].into_iter().enumerate(){
      c.extend([LocalGet($e),call!(MOUSE,key,"()I"),LocalGet($i),call!(AWT,size,"()I"),I32LtU]);
      if index>0{c.push(I32And);}
   }
 }}}
    match k {
        "<init>" if n == ui::CHANGE => {
            for (key, ty, i) in [("menu", ui::MENU_TYPE, 2), ("ui", ui::MENU_UI, 3)] {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(i),
                    store(class, slot(l, class, m, n, key, ty)?),
                ]);
            }
        }
        "<init>" => {
            if n == ui::HANDLER {
                let ty = l.classes.load(MENU_DRAG)?;
                let init = l
                    .construct(class, &method(MENU_DRAG, k, DRAG_INIT), ty, class)?
                    .context("menu drag handler")?;
                c.extend([LocalGet(0), LocalGet(1), LocalGet(2), Call(init)]);
            }
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, slot(l, class, m, n, "owner", ui::outer(n))?),
            ]);
        }
        "getPath" => {
            locals.extend([PAYLOAD, I, PAYLOAD, PAYLOAD]);
            global(l, class, &mut c)?;
            c.extend([
                call!(MENUS, "getSelectedPath", GET_MENU),
                LocalTee(1),
                cast(arr),
                ArrayLen,
                LocalTee(2),
                I32Eqz,
                If(E),
                I32Const(0),
                l.new_array(arr),
                Return,
                End,
            ]);
            item!(0);
            c.extend([
                call!(AWT, "getParent", "()Ljava/awt/Container;"),
                LocalSet(3),
                Block(E),
                Loop(E),
                LocalGet(2),
                I32Eqz,
                BrIf(1),
                LocalGet(1),
                cast(arr),
                LocalGet(2),
                I32Const(1),
                I32Sub,
                ArrayGet(arr),
                call!(ELEMENT, "getComponent", "()Ljava/awt/Component;"),
                LocalGet(3),
                RefEq,
                BrIf(1),
                LocalGet(2),
                I32Const(1),
                I32Sub,
                LocalSet(2),
                Br(0),
                End,
                End,
            ]);
            copy(l, &mut c, 1, 2, 4, 1)?;
            c.extend([LocalGet(4), cast(arr), LocalGet(2)]);
            item!(0);
            c.extend([ArraySet(arr), LocalGet(4)]);
        }
        "processMouseEvent" => {
            locals.extend([I, PAYLOAD]);
            inside!(1, 2);
            c.extend([
                If(E),
                LocalGet(2),
                call!(MOUSE, "getID", "()I"),
                I32Const(502),
                I32Eq,
                If(E),
                LocalGet(4),
                call!(MENUS, "clearSelectedPath", "()V"),
                LocalGet(1),
                I32Const(0),
                call!(B, "doClick", "(I)V"),
            ]);
            if n == ui::RADIO {
                c.extend([LocalGet(1), I32Const(0), call!(ITEM, "setArmed", "(Z)V")]);
            }
            c.extend([
                Else,
                LocalGet(4),
                LocalGet(3),
                call!(MENUS, "setSelectedPath", SET_MENU),
                End,
                Else,
                LocalGet(1),
                call!(ITEM, "isArmed", "()Z"),
                If(E),
                LocalGet(3),
                cast(arr),
                ArrayLen,
                I32Const(1),
                I32Sub,
                LocalTee(5),
                I32Const(0),
                I32GeS,
                If(E),
            ]);
            copy(l, &mut c, 3, 5, 6, 0)?;
            c.extend([
                LocalGet(4),
                LocalGet(6),
                call!(MENUS, "setSelectedPath", SET_MENU),
                End,
                End,
                End,
            ]);
        }
        "propertyChange" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            owner!();
            c.extend([
                LocalSet(2),
                LocalGet(1),
                call!(
                    "java/beans/PropertyChangeEvent",
                    "getPropertyName",
                    button::PREFIX
                ),
                LocalSet(3),
            ]);
            caption::property(l, class, &mut c, true)?;
            for s in ["accelerator", "mnemonic", "displayedMnemonic", "labelFor"] {
                c.extend([
                    lit!(s),
                    LocalGet(3),
                    call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                    If(E),
                    LocalGet(2),
                    call!(BASE, "updateAcceleratorBinding", "()V"),
                    Return,
                    End,
                ]);
            }
            c.extend([
                lit!("iconTextGap"),
                LocalGet(3),
                call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                If(E),
                LocalGet(2),
                cast(base),
            ]);
            item!(2);
            c.extend([
                call!(B, "getIconTextGap", "()I"),
                store(base, slot(l, class, m, BASE, "defaultTextIconGap", "I")?),
                End,
            ]);
        }
        "stateChanged" | "mouseMoved" | "mouseClicked" | "menuKeyPressed" | "menuKeyReleased" => {}
        "menuKeyTyped" => {
            locals.extend([
                PAYLOAD, PAYLOAD, PAYLOAD, I, PAYLOAD, PAYLOAD, PAYLOAD, I, PAYLOAD,
            ]);
            let lower = l.call(
                class,
                &method("java/lang/Character", "toLowerCase", "(C)C"),
                false,
            )?;
            owner!();
            c.push(LocalSet(2));
            item!(2);
            c.extend([
                LocalTee(3),
                call!(B, "getMnemonic", "()I"),
                Call(lower),
                LocalGet(1),
                call!(KEY, "getKeyChar", "()C"),
                Call(lower),
                I32Eq,
                If(E),
                LocalGet(1),
                call!(KEY, "getPath", GET_MENU),
                LocalTee(4),
                cast(arr),
                ArrayLen,
                LocalSet(5),
                LocalGet(3),
                call!(MENU, "getPopupMenu", GET_POPUP),
                LocalSet(6),
            ]);
            copy(l, &mut c, 4, 5, 7, 1)?;
            c.extend([
                LocalGet(7),
                cast(arr),
                LocalGet(5),
                LocalGet(6),
                ArraySet(arr),
                LocalGet(6),
                call!(POPUP, "getSubElements", GET_MENU),
                LocalSet(8),
                Block(E),
                Loop(E),
                LocalGet(9),
                LocalGet(8),
                cast(arr),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(8),
                cast(arr),
                LocalGet(9),
                ArrayGet(arr),
                LocalSet(10),
                LocalGet(9),
                I32Const(1),
                I32Add,
                LocalSet(9),
                LocalGet(10),
                RefIsNull,
                BrIf(0),
                LocalGet(10),
                call!(ELEMENT, "getComponent", "()Ljava/awt/Component;"),
                call!(AWT, "isVisible", "()Z"),
                I32Eqz,
                BrIf(0),
                LocalGet(10),
                call!(ELEMENT, "getComponent", "()Ljava/awt/Component;"),
                call!(AWT, "isEnabled", "()Z"),
                I32Eqz,
                BrIf(0),
                LocalGet(5),
                I32Const(1),
                I32Add,
                LocalSet(5),
            ]);
            copy(l, &mut c, 7, 5, 4, 1)?;
            c.extend([
                LocalGet(4),
                cast(arr),
                LocalGet(5),
                LocalGet(10),
                ArraySet(arr),
                LocalGet(4),
                LocalSet(7),
                End,
                End,
                LocalGet(1),
                call!(KEY, "getMenuSelectionManager", DEFAULT),
                LocalGet(7),
                call!(MENUS, "setSelectedPath", SET_MENU),
                LocalGet(1),
                call!(KEY, "consume", "()V"),
                End,
            ]);
        }
        "mousePressed" | "mouseReleased" | "mouseEntered" | "mouseExited" | "mouseDragged" => {
            // 2 delegate, 3 item, 4 manager, 5 path, 6 length, 7 replacement, 8 popup.
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I, PAYLOAD, PAYLOAD]);
            owner!();
            c.push(LocalSet(2));
            item!(2);
            c.push(LocalSet(3));
            global(l, class, &mut c)?;
            c.extend([
                LocalSet(4),
                LocalGet(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(MENU)?)),
                If(E),
                LocalGet(3),
                call!(AWT, "isEnabled", "()Z"),
                I32Eqz,
                If(E),
                Return,
                End,
            ]);
            if matches!(k, "mousePressed" | "mouseEntered") {
                c.extend([
                    LocalGet(4),
                    call!(MENUS, "getSelectedPath", GET_MENU),
                    LocalTee(5),
                    cast(arr),
                    ArrayLen,
                    LocalSet(6),
                    LocalGet(3),
                    call!(MENU, "getPopupMenu", GET_POPUP),
                    LocalSet(8),
                    LocalGet(3),
                    call!(MENU, "isTopLevelMenu", "()Z"),
                    If(E),
                ]);
                if k == "mouseEntered" {
                    c.extend([LocalGet(6), I32Eqz, If(E), Return, End]);
                } else {
                    c.extend([
                        LocalGet(3),
                        call!(B, "isSelected", "()Z"),
                        LocalGet(8),
                        call!(AWT, "isShowing", "()Z"),
                        I32And,
                        If(E),
                        LocalGet(4),
                        call!(MENUS, "clearSelectedPath", "()V"),
                        Return,
                        End,
                    ]);
                }
                c.extend([
                    I32Const(2),
                    LocalTee(6),
                    l.new_array(arr),
                    LocalTee(5),
                    cast(arr),
                    I32Const(0),
                    LocalGet(3),
                    call!(AWT, "getParent", "()Ljava/awt/Container;"),
                    ArraySet(arr),
                    LocalGet(5),
                    cast(arr),
                    I32Const(1),
                    LocalGet(3),
                    ArraySet(arr),
                    Else,
                    LocalGet(2),
                    call!(BASE, "getPath", GET_MENU),
                    LocalTee(5),
                    cast(arr),
                    ArrayLen,
                    LocalSet(6),
                    LocalGet(3),
                    call!(MENU, "getDelay", "()I"),
                    If(E),
                    LocalGet(4),
                    LocalGet(5),
                    call!(MENUS, "setSelectedPath", SET_MENU),
                    LocalGet(2),
                    LocalGet(3),
                    call!(ui::MENU, "setupPostTimer", ui::MENU_ARG),
                    Return,
                    End,
                    End,
                ]);
                append(l, class, &mut c, 5, 6, 8, 7)?;
            }
            if matches!(k, "mouseReleased" | "mouseDragged") {
                c.extend([
                    LocalGet(4),
                    LocalGet(1),
                    call!(MENUS, "processMouseEvent", button::MOUSE),
                ]);
            }
            if k == "mouseReleased" {
                c.extend([
                    LocalGet(1),
                    call!(MOUSE, "isConsumed", "()Z"),
                    I32Eqz,
                    If(E),
                    LocalGet(4),
                    call!(MENUS, "clearSelectedPath", "()V"),
                    End,
                ]);
            }
            c.extend([Return, End]);
            match k {
                "mouseEntered" | "mouseExited" => {
                    c.extend([
                        LocalGet(1),
                        call!(MOUSE, "getModifiers", "()I"),
                        I32Const(28),
                        I32And,
                        If(E),
                        LocalGet(4),
                        LocalGet(1),
                        call!(MENUS, "processMouseEvent", button::MOUSE),
                        Return,
                        End,
                    ]);
                    if k == "mouseEntered" {
                        c.extend([
                            LocalGet(4),
                            LocalGet(2),
                            call!(BASE, "getPath", GET_MENU),
                            call!(MENUS, "setSelectedPath", SET_MENU),
                        ]);
                    } else {
                        c.extend([
                            LocalGet(4),
                            call!(MENUS, "getSelectedPath", GET_MENU),
                            LocalTee(5),
                            cast(arr),
                            ArrayLen,
                            I32Const(1),
                            I32Sub,
                            LocalTee(6),
                            I32Const(0),
                            I32GtS,
                            If(E),
                            LocalGet(5),
                            cast(arr),
                            LocalGet(6),
                            ArrayGet(arr),
                            LocalGet(3),
                            RefEq,
                            If(E),
                        ]);
                        copy(l, &mut c, 5, 6, 7, 0)?;
                        c.extend([
                            LocalGet(4),
                            LocalGet(7),
                            call!(MENUS, "setSelectedPath", SET_MENU),
                            End,
                            End,
                        ]);
                    }
                }
                "mouseReleased" => {
                    c.extend([
                        LocalGet(3),
                        call!(AWT, "isEnabled", "()Z"),
                        I32Eqz,
                        If(E),
                        Return,
                        End,
                    ]);
                    inside!(3, 1);
                    c.extend([
                        If(E),
                        LocalGet(2),
                        LocalGet(4),
                        call!(BASE, "doClick", "(Ljavax/swing/MenuSelectionManager;)V"),
                        Else,
                        LocalGet(4),
                        LocalGet(1),
                        call!(MENUS, "processMouseEvent", button::MOUSE),
                        End,
                    ]);
                }
                "mouseDragged" => c.extend([
                    LocalGet(4),
                    LocalGet(1),
                    call!(MENUS, "processMouseEvent", button::MOUSE),
                ]),
                _ => {}
            }
        }
        _ => bail!("unknown menu callback {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
