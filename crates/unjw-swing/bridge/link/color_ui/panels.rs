use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let mut locals = vec![];
    let handler = m.class == u::HANDLER;
    ops!(l, class, m, c, if handler { 2 } else { 0 });
    if m.name == "<init>" {
        c.extend([
            LocalGet(0),
            cast(class),
            LocalGet(1),
            store(class, slot(l, class, m, u::HANDLER, "this$0", u::OUTER)?),
            End,
        ]);
        return Ok(Body::new(locals, c));
    }
    if handler {
        locals.extend([PAYLOAD, PAYLOAD]);
        field(
            class,
            read_slot(l, class, m, u::HANDLER, "this$0", u::OUTER)?,
            0,
            &mut c,
        );
        c.extend([
            LocalSet(2),
            LocalGet(1),
            call!(EVENT, "getPropertyName", "()Ljava/lang/String;"),
            LocalSet(3),
        ]);
        for prop in ["chooserPanels", "previewPanel", "selectionModel"] {
            c.extend([
                lit!(prop),
                LocalGet(3),
                call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                If(E),
            ]);
            match prop {
                "chooserPanels" => c.extend([
                    LocalGet(2),
                    LocalGet(1),
                    call!(u::BASIC, "panelsChanged", u::PROP),
                ]),
                "previewPanel" => {
                    for op in ["uninstallPreviewPanel", "installPreviewPanel"] {
                        c.extend([LocalGet(2), call!(u::BASIC, op, "()V")]);
                    }
                }
                _ => {
                    for (getter, op) in [
                        ("getOldValue", "removeChangeListener"),
                        ("getNewValue", "addChangeListener"),
                    ] {
                        c.extend([LocalGet(1), call!(EVENT, getter, "()Ljava/lang/Object;")]);
                        read!("previewListener", u::CHANGE);
                        c.push(call!(cc::API, op, CHANGE_DESC));
                    }
                    read!("previewListener", u::CHANGE);
                    c.extend([
                        RefNull(NULL_REF),
                        call!(
                            "javax/swing/event/ChangeListener",
                            "stateChanged",
                            CHANGE_EVENT
                        ),
                    ]);
                }
            }
            c.push(End);
        }
    } else {
        // Each panel has its own wrapper so that its preferred dimensions are
        // independent of the selected tab's area.
        locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, I, I, I]);
        let arr = l.classes.load(cc::PANELS)?;
        macro_rules! notify {
            ($k:expr) => {{
                let f = l
                    .virtual_call(class, &method(cc::PANEL_BASE, $k, cc::INSTALL), false)?
                    .0;
                c.extend([LocalGet(2), cast(arr)]);
                chooser!();
                c.extend([RefFunc(f), Call(l.import(Import::SwingNotifyPanels))]);
            }};
        }
        c.extend([
            LocalGet(1),
            call!(EVENT, "getOldValue", "()Ljava/lang/Object;"),
            LocalSet(2),
        ]);
        notify!("uninstallChooserPanel");
        read!("tabbedPane", u::TABS);
        c.push(call!(TABS, "removeAll", "()V"));
        read!("singlePanel", u::PANEL);
        c.push(call!(CON, "removeAll", "()V"));

        // Preserve the host when changing the panel count. In particular,
        // removing the last chooser leaves the empty single-panel host in
        // place, including during uninstallDefaultChoosers.
        c.extend([
            LocalGet(2),
            cast(arr),
            ArrayLen,
            LocalSet(7),
            LocalGet(1),
            call!(EVENT, "getNewValue", "()Ljava/lang/Object;"),
            LocalTee(2),
            cast(arr),
            ArrayLen,
            LocalTee(6),
            I32Const(2),
            I32LtU,
            If(E),
        ]);
        chooser!();
        read!("tabbedPane", u::TABS);
        c.extend([
            call!(CON, "remove", REMOVE),
            LocalGet(6),
            I32Eqz,
            If(E),
            Return,
            End,
            Else,
            LocalGet(7),
            I32Const(2),
            I32LtU,
            If(E),
        ]);
        chooser!();
        read!("singlePanel", u::PANEL);
        c.push(call!(CON, "remove", REMOVE));
        chooser!();
        read!("tabbedPane", u::TABS);
        c.extend([lit!("Center"), call!(CON, "add", PLACE), End, End]);
        let id = l.allocate(class, PANEL)?;
        c.extend([
            Block(E),
            Loop(E),
            LocalGet(5),
            LocalGet(6),
            I32GeU,
            BrIf(1),
            LocalGet(2),
            cast(arr),
            LocalGet(5),
            ArrayGet(arr),
            LocalSet(3),
            l.new_object(id),
            LocalTee(4),
            ctor!(PANEL, "()V", id),
            LocalGet(4),
            I32Const(1),
            call!(JC, "setInheritsPopupMenu", "(Z)V"),
            LocalGet(4),
            LocalGet(3),
            call!(CON, "add", ADD),
            Drop,
            LocalGet(6),
            I32Const(1),
            I32Eq,
            If(E),
        ]);
        read!("singlePanel", u::PANEL);
        c.extend([LocalGet(4), lit!("Center"), call!(CON, "add", PLACE)]);
        chooser!();
        read!("singlePanel", u::PANEL);
        c.extend([call!(CON, "add", ADD), Drop, Else]);
        read!("tabbedPane", u::TABS);
        c.extend([
            LocalGet(3),
            call!(cc::PANEL_BASE, "getDisplayName", "()Ljava/lang/String;"),
            LocalGet(4),
            call!(TABS, "addTab", "(Ljava/lang/String;Ljava/awt/Component;)V"),
            LocalGet(3),
            call!(cc::PANEL_BASE, "getMnemonic", "()I"),
            LocalTee(7),
            I32Const(0),
            I32GtS,
            If(E),
        ]);
        read!("tabbedPane", u::TABS);
        c.extend([
            LocalGet(5),
            LocalGet(7),
            call!(TABS, "setMnemonicAt", "(II)V"),
            LocalGet(3),
            call!(cc::PANEL_BASE, "getDisplayedMnemonicIndex", "()I"),
            LocalTee(7),
            I32Const(0),
            I32GeS,
            If(E),
        ]);
        read!("tabbedPane", u::TABS);
        c.extend([
            LocalGet(5),
            LocalGet(7),
            call!(TABS, "setDisplayedMnemonicIndexAt", "(II)V"),
            End,
            End,
            End,
            LocalGet(5),
            I32Const(1),
            I32Add,
            LocalSet(5),
            Br(0),
            End,
            End,
        ]);
        notify!("installChooserPanel");
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
