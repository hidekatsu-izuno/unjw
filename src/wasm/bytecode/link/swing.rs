//! Bind the primitive Rust models to Java object fields. References and
//! virtual calls (including subclass overrides) must stay in the guest heap.
use super::super::documents::{cast, field, nonnull, throw};
use super::*;
use W::*;
mod button;
mod component;
use crate::java::classfile::swing::button::*;
use crate::java::classfile::swing::component::ABSTRACT_BUTTON;
mod column;
mod events;
mod filter;
mod frame;
mod geometry;
mod laf;
mod list;
mod menu;
mod path;
mod resources;
mod rows;
mod sorter;
mod text;
mod tree_selection;
use crate::java::classfile::swing::undo::*;
mod tree_events;
use crate::java::classfile::swing::path::{
    PATH, TREE_ARRAY, TREE_EVENT, TREE_HELPER, TREE_LISTENER,
};
use crate::java::classfile::swing::text::{BASE_DOC, DOC_ARRAY, DOC_LISTENER, DOC_NODE};
mod selection;
mod size;
use crate::java::classfile::swing::selection::*;
mod table;
mod tree;
use crate::java::classfile::swing::list::{BASE, COMBO, DATA, DATA_ARRAY, DATA_LISTENER, LIST};
use crate::java::classfile::swing::table::*;
const EVENT: &str = "javax/swing/event/ChangeEvent";
const LISTENER: &str = "javax/swing/event/ChangeListener";
const NODE: &str = "javax/swing/UnjwListener";

fn method(class: &str, name: &str, descriptor: &str) -> MethodRef {
    MethodRef {
        class: class.into(),
        name: name.into(),
        descriptor: descriptor.into(),
    }
}
fn store(class: u32, index: u32) -> W<'static> {
    StructSet {
        struct_type_index: class,
        field_index: index,
    }
}
fn slot<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    owner: &str,
    key: &str,
    ty: &str,
) -> Result<u32> {
    Ok(l.field(
        class,
        m,
        &FieldRef {
            class: owner.into(),
            name: key.into(),
            descriptor: ty.into(),
        },
        false,
        true,
    )?
    .index)
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    if crate::java::classfile::swing::rows::binding(&m.class) {
        return rows::bind(l, class, m);
    }
    if crate::java::classfile::swing::frame::binding(&m.class) {
        return frame::bind(l, class, m);
    }
    if m.class == crate::java::classfile::swing::tree_selection::CHOICE {
        return tree_selection::bind(l, class, m);
    }
    if crate::java::classfile::swing::filter::binding(&m.class) {
        return filter::bind(l, class, m);
    }
    if crate::java::classfile::swing::sorter::binding(&m.class) {
        return sorter::bind(l, class, m);
    }
    if crate::java::classfile::swing::menu::binding(&m.class) {
        return menu::bind(l, class, m);
    }
    if m.class == crate::java::classfile::swing::UTILITIES
        && matches!(m.name.as_str(), "invokeLater" | "isEventDispatchThread")
    {
        let mut c = vec![];
        let key = if m.name == "invokeLater" {
            c.push(LocalGet(0));
            "invokeLater"
        } else {
            "isDispatchThread"
        };
        c.extend([
            Call(l.call(
                class,
                &method("java/awt/EventQueue", key, &m.descriptor),
                false,
            )?),
            End,
        ]);
        return Ok(Body::new([], c));
    }
    if crate::java::classfile::swing::column::binding(&m.class) {
        return column::bind(l, class, m);
    }
    if crate::java::classfile::swing::events::binding(&m.class) {
        return events::bind(l, class, m);
    }
    if crate::java::classfile::swing::undo::binding(&m.class)
        || crate::java::classfile::swing::text::binding(&m.class)
    {
        if m.class == BASE_DOC && m.name.contains("Listener") {
            let mut c = vec![];
            nonnull(0, l, &mut c);
            return listeners(l, class, m, c);
        }
        return text::bind(l, class, m);
    }
    if crate::java::classfile::swing::laf::binding(&m.class) {
        return laf::bind(l, class, m);
    }
    if m.class == crate::java::classfile::swing::UTILITIES {
        return geometry::bind(l, class, m);
    }
    if crate::java::classfile::swing::resources::binding(&m.class) {
        return resources::bind(l, class, m);
    }
    if m.class == crate::java::classfile::swing::size::SIZE {
        return size::bind(l, class, m);
    }
    let mut code = vec![];
    nonnull(0, l, &mut code);
    if crate::java::classfile::swing::component::binding(&m.class) {
        if m.class == ABSTRACT_BUTTON {
            if m.name.contains("Listener") || m.name == "fireStateChanged" {
                return listeners(l, class, m, code);
            }
            if m.name.starts_with("fire") {
                return button::bind(l, class, m, code);
            }
        }
        return component::bind(l, class, m, code);
    }
    if matches!(m.class.as_str(), BUTTON | TOGGLE | GROUP) {
        if m.name.contains("Listener") || m.name == "fireStateChanged" {
            return listeners(l, class, m, code);
        }
        return button::bind(l, class, m, code);
    }
    if matches!(m.class.as_str(), SELECTION | SELECTION_EVENT) {
        if m.name.contains("Listener") {
            return listeners(l, class, m, code);
        }
        return selection::bind(l, class, m, code);
    }
    if matches!(m.class.as_str(), PATH | TREE_EVENT) {
        return path::bind(l, class, m, code);
    }
    if m.class == tree::TREE && m.name.contains("Listener") {
        return listeners(l, class, m, code);
    }
    if matches!(m.class.as_str(), tree::MUTABLE_NODE | tree::TREE) {
        return tree::bind(l, class, m, code);
    }
    if matches!(m.class.as_str(), LIST | COMBO | DATA)
        || m.class == BASE && (m.name == "<init>" || m.name.starts_with("fire"))
    {
        return list::bind(l, class, m, code);
    }
    if matches!(m.class.as_str(), TABLE | TABLE_BASE | TABLE_EVENT) {
        if m.class == TABLE_BASE && m.name.contains("Listener") {
            return listeners(l, class, m, code);
        }
        return table::bind(l, class, m, code);
    }
    if m.class == EVENT {
        let parent = l.classes.load("java/util/EventObject")?;
        let target = method("java/util/EventObject", "<init>", "(Ljava/lang/Object;)V");
        let init = l
            .construct(class, &target, parent, class)?
            .context("EventObject constructor")?;
        code.extend([LocalGet(0), LocalGet(1), Call(init), End]);
        return Ok(Body::new([], code));
    }
    let key = m.name.as_str();
    if m.class == BASE
        || matches!(
            key,
            "addChangeListener"
                | "removeChangeListener"
                | "fireStateChanged"
                | "getChangeListeners"
                | "getListeners"
        )
    {
        return listeners(l, class, m, code);
    }
    if m.class == crate::java::classfile::swing::SINGLE {
        let index = slot(l, class, m, &m.class, "index", "I")?;
        let mut locals = vec![];
        match key {
            "<init>" => code.extend([LocalGet(0), cast(class), I32Const(-1), store(class, index)]),
            "getSelectedIndex" => field(class, index, 0, &mut code),
            "isSelected" => {
                let getter = l
                    .virtual_call(class, &method(&m.class, "getSelectedIndex", "()I"), false)?
                    .0;
                code.extend([LocalGet(0), Call(getter), I32Const(-1), I32Ne]);
            }
            "clearSelection" => {
                let setter = l
                    .virtual_call(class, &method(&m.class, "setSelectedIndex", "(I)V"), false)?
                    .0;
                code.extend([LocalGet(0), I32Const(-1), Call(setter)]);
            }
            "setSelectedIndex" => {
                let fire = l
                    .virtual_call(class, &method(&m.class, "fireStateChanged", "()V"), false)?
                    .0;
                locals.push(ValType::I32);
                code.extend([LocalGet(0), cast(class)]);
                field(class, index, 0, &mut code);
                code.extend([
                    LocalGet(1),
                    Call(l.import(Import::SwingSingleSelection)),
                    LocalSet(2),
                    store(class, index),
                    LocalGet(2),
                    If(BlockType::Empty),
                    LocalGet(0),
                    Call(fire),
                    End,
                ]);
            }
            _ => bail!("unknown selection method {key}"),
        }
        code.push(End);
        return Ok(Body::new(locals, code));
    }
    let mut fields = [0; 5];
    for (i, name) in ["value", "extent", "min", "max", "isAdjusting"]
        .iter()
        .enumerate()
    {
        fields[i] = slot(l, class, m, &m.class, name, if i == 4 { "Z" } else { "I" })?;
    }
    let properties = ["Value", "Extent", "Minimum", "Maximum", "ValueIsAdjusting"];
    if let Some(get) = key.strip_prefix("get") {
        let i = properties
            .iter()
            .position(|&s| s == get)
            .context("range getter")?;
        field(class, fields[i], 0, &mut code);
        code.push(End);
        return Ok(Body::new([], code));
    }
    let (op, args) = match key {
        "<init>" => (0, if m.descriptor == "()V" { 0 } else { 4 }),
        "setRangeProperties" => (6, 5),
        _ => (
            1 + properties
                .iter()
                .position(|&s| Some(s) == key.strip_prefix("set"))
                .context("range setter")? as i32,
            1,
        ),
    };
    code.push(I32Const(op));
    for i in fields {
        field(class, i, 0, &mut code);
    }
    for i in 1..=5 {
        code.push(if i <= args {
            LocalGet(i)
        } else if args == 0 && i == 4 {
            I32Const(100)
        } else {
            I32Const(0)
        });
    }
    code.push(Call(l.import(Import::SwingRange)));
    let base = args + 1;
    let status = base + 5;
    for i in (base..=status).rev() {
        code.push(LocalSet(i));
    }
    if op == 0 {
        code.extend([LocalGet(status), If(BlockType::Empty)]);
        throw(Builtin::IllegalArgumentException, l, &mut code);
        code.push(End);
    }
    for (i, index) in fields.into_iter().enumerate() {
        code.extend([
            LocalGet(0),
            cast(class),
            LocalGet(base + i as u32),
            store(class, index),
        ]);
    }
    if op != 0 {
        let fire = l
            .virtual_call(class, &method(&m.class, "fireStateChanged", "()V"), false)?
            .0;
        code.extend([
            LocalGet(status),
            If(BlockType::Empty),
            LocalGet(0),
            Call(fire),
            End,
        ]);
    }
    code.push(End);
    Ok(Body::new([ValType::I32; 6], code))
}

fn listeners<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let (head_name, button_type) = if m.name.contains("UndoableEditListener") {
        ("undoListeners", Some((UNDO_LISTENER, UNDO_ARRAY)))
    } else if m.name.contains("ActionListener") {
        ("actions", Some((ACTION_LISTENER, ACTION_ARRAY)))
    } else if m.name.contains("ItemListener") {
        ("items", Some((ITEM_LISTENER, ITEM_ARRAY)))
    } else {
        ("listeners", None)
    };
    if m.class == BASE_DOC && m.name == "getListeners" {
        let ty = l.classes.load(UNDO_LISTENER)?;
        let getter = l
            .virtual_call(
                class,
                &method(
                    BASE_DOC,
                    "getUndoableEditListeners",
                    "()[Ljavax/swing/event/UndoableEditListener;",
                ),
                false,
            )?
            .0;
        c.extend([
            LocalGet(1),
            Call(l.class_mirror(ty).1),
            RefEq,
            If(BlockType::Empty),
            LocalGet(0),
            Call(getter),
            Return,
            End,
        ]);
    }
    if matches!(m.class.as_str(), BUTTON | ABSTRACT_BUTTON) && m.name == "getListeners" {
        for (ty, array, key) in [
            (ACTION_LISTENER, ACTION_ARRAY, "getActionListeners"),
            (ITEM_LISTENER, ITEM_ARRAY, "getItemListeners"),
        ] {
            let id = l.classes.load(ty)?;
            let getter = l
                .virtual_call(class, &method(&m.class, key, &format!("(){array}")), false)?
                .0;
            c.extend([
                LocalGet(1),
                Call(l.class_mirror(id).1),
                RefEq,
                If(BlockType::Empty),
                LocalGet(0),
                Call(getter),
                Return,
                End,
            ]);
        }
    }
    let head = slot(l, class, m, &m.class, head_name, "Ljava/lang/Object;")?;
    let helper = if m.class == BASE_DOC {
        DOC_NODE
    } else if m.class == tree::TREE {
        TREE_HELPER
    } else if m.class == TABLE_BASE {
        TABLE_NODE
    } else {
        NODE
    };
    let node = l.allocate(class, helper)?;
    let listener = slot(l, class, m, helper, "listener", "Ljava/lang/Object;")?;
    let next = slot(l, class, m, helper, "next", "Ljava/lang/Object;")?;
    match m.name.as_str() {
        "addUndoableEditListener"
        | "addDocumentListener"
        | "addActionListener"
        | "addItemListener"
        | "addTreeModelListener"
        | "addListSelectionListener"
        | "addTableModelListener"
        | "addChangeListener"
        | "addListDataListener" => {
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(BlockType::Empty),
                Return,
                End,
                l.new_object(node),
                LocalSet(2),
                LocalGet(2),
                cast(node),
                LocalGet(1),
                store(node, listener),
                LocalGet(2),
                cast(node),
            ]);
            field(class, head, 0, &mut c);
            c.extend([
                store(node, next),
                LocalGet(0),
                cast(class),
                LocalGet(2),
                store(class, head),
                End,
            ]);
            Ok(Body::new([PAYLOAD], c))
        }
        "removeUndoableEditListener"
        | "removeDocumentListener"
        | "removeActionListener"
        | "removeItemListener"
        | "removeTreeModelListener"
        | "removeListSelectionListener"
        | "removeTableModelListener"
        | "removeChangeListener"
        | "removeListDataListener" => {
            let equals = l
                .virtual_call(
                    class,
                    &method("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                    false,
                )?
                .0;
            c.extend([LocalGet(1), RefIsNull, If(BlockType::Empty), Return, End]);
            field(class, head, 0, &mut c);
            c.extend([
                LocalSet(2),
                Block(BlockType::Empty),
                Loop(BlockType::Empty),
                LocalGet(2),
                RefIsNull,
                BrIf(1),
            ]);
            field(node, listener, 2, &mut c);
            c.extend([
                LocalGet(1),
                Call(equals),
                If(BlockType::Empty),
                LocalGet(3),
                RefIsNull,
                If(BlockType::Empty),
                LocalGet(0),
                cast(class),
            ]);
            field(node, next, 2, &mut c);
            c.extend([store(class, head), Else, LocalGet(3), cast(node)]);
            field(node, next, 2, &mut c);
            c.extend([
                store(node, next),
                End,
                Return,
                End,
                LocalGet(2),
                LocalSet(3),
            ]);
            field(node, next, 2, &mut c);
            c.extend([LocalSet(2), Br(0), End, End, End]);
            Ok(Body::new([PAYLOAD; 2], c))
        }
        "getUndoableEditListeners"
        | "getDocumentListeners"
        | "getActionListeners"
        | "getItemListeners"
        | "getTreeModelListeners"
        | "getListSelectionListeners"
        | "getTableModelListeners"
        | "getListDataListeners"
        | "getChangeListeners"
        | "getListeners"
        | "fireStateChanged" => {
            let typed = m.name == "getListeners";
            let dispatch = m.name == "fireStateChanged";
            let (listener_type, array_type) = if let Some(pair) = button_type {
                pair
            } else if m.class == BASE {
                (DATA_LISTENER, DATA_ARRAY)
            } else if m.class == BASE_DOC {
                (DOC_LISTENER, DOC_ARRAY)
            } else if m.class == TABLE_BASE {
                (TABLE_LISTENER, TABLE_ARRAY)
            } else if m.class == SELECTION {
                (SELECTION_LISTENER, SELECTION_ARRAY)
            } else if m.class == tree::TREE {
                (TREE_LISTENER, TREE_ARRAY)
            } else {
                (LISTENER, "[Ljavax/swing/event/ChangeListener;")
            };
            let array = l.classes.load(array_type)?;
            if typed {
                nonnull(1, l, &mut c);
                let ty = l.classes.load(listener_type)?;
                let other = l.call(
                    class,
                    &method(
                        "java/lang/reflect/Array",
                        "newInstance",
                        "(Ljava/lang/Class;I)Ljava/lang/Object;",
                    ),
                    false,
                )?;
                c.extend([
                    LocalGet(1),
                    Call(l.class_mirror(ty).1),
                    RefEq,
                    I32Eqz,
                    If(BlockType::Empty),
                    LocalGet(1),
                    I32Const(0),
                    Call(other),
                    Return,
                    End,
                ]);
            }
            // Snapshot in reverse registration order before invoking application
            // code. A listener may change the registration list reentrantly.
            let cursor = if typed { 2 } else { 1 };
            let snapshot = cursor + 1;
            let count = cursor + 2;
            let mut locals = vec![PAYLOAD, PAYLOAD, ValType::I32];
            field(class, head, 0, &mut c);
            c.push(LocalSet(cursor));
            for copy in [false, true] {
                if copy {
                    c.extend([
                        LocalGet(count),
                        l.new_array(array),
                        LocalSet(snapshot),
                        I32Const(0),
                        LocalSet(count),
                    ]);
                    field(class, head, 0, &mut c);
                    c.push(LocalSet(cursor));
                }
                c.extend([
                    Block(BlockType::Empty),
                    Loop(BlockType::Empty),
                    LocalGet(cursor),
                    RefIsNull,
                    BrIf(1),
                ]);
                if copy {
                    c.extend([LocalGet(snapshot), cast(array), LocalGet(count)]);
                    field(node, listener, cursor, &mut c);
                    c.push(ArraySet(array));
                }
                field(node, next, cursor, &mut c);
                c.extend([
                    LocalSet(cursor),
                    LocalGet(count),
                    I32Const(1),
                    I32Add,
                    LocalSet(count),
                    Br(0),
                    End,
                    End,
                ]);
                if !copy && dispatch {
                    c.extend([LocalGet(count), I32Eqz, If(BlockType::Empty), Return, End]);
                }
            }
            if !dispatch {
                c.extend([LocalGet(snapshot), End]);
                return Ok(Body::new(locals, c));
            }
            let current = slot(
                l,
                class,
                m,
                &m.class,
                "changeEvent",
                "Ljavax/swing/event/ChangeEvent;",
            )?;
            let event = l.allocate(class, EVENT)?;
            let ctor = method(EVENT, "<init>", "(Ljava/lang/Object;)V");
            let init = l
                .construct(class, &ctor, event, event)?
                .context("ChangeEvent constructor")?;
            let notify = l
                .virtual_call(
                    class,
                    &method(
                        LISTENER,
                        "stateChanged",
                        "(Ljavax/swing/event/ChangeEvent;)V",
                    ),
                    true,
                )?
                .0;
            field(class, current, 0, &mut c);
            c.extend([
                LocalTee(cursor),
                RefIsNull,
                If(BlockType::Empty),
                l.new_object(event),
                LocalTee(cursor),
                LocalGet(0),
                Call(init),
                LocalGet(0),
                cast(class),
                LocalGet(cursor),
                store(class, current),
                End,
            ]);
            let index = count + 1;
            locals.push(ValType::I32);
            c.extend([
                Loop(BlockType::Empty),
                LocalGet(snapshot),
                cast(array),
                LocalGet(index),
                ArrayGet(array),
                LocalGet(cursor),
                Call(notify),
                LocalGet(index),
                I32Const(1),
                I32Add,
                LocalTee(index),
                LocalGet(count),
                I32LtU,
                BrIf(0),
                End,
                End,
            ]);
            Ok(Body::new(locals, c))
        }
        _ => bail!("unknown change listener method"),
    }
}
