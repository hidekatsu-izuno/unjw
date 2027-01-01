//! Keep Java references in the guest Vector. The Rust model supplies event
//! intervals and selection decisions. Virtual calls preserve subclass hooks.
use super::*;
use unjw_swing::api::list::{CALLBACKS, FIRE_DESC, FIRES};
use unjw_swing::ListEdit;

const VECTOR: &str = "java/util/Vector";
const GET: &str = "(I)Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;)V";
const INSERT: &str = "(Ljava/lang/Object;I)V";
const EVENT_CTOR: &str = "(Ljava/lang/Object;III)V";
const EMPTY: BlockType = BlockType::Empty;
type Op = W<'static>;

pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    if m.class == DATA {
        let mut fields = [0; 3];
        for (i, name) in ["type", "index0", "index1"].iter().enumerate() {
            fields[i] = slot(l, class, m, DATA, name, "I")?;
        }
        if m.name == "<init>" {
            let parent = l.classes.load("java/util/EventObject")?;
            let ctor = method("java/util/EventObject", "<init>", "(Ljava/lang/Object;)V");
            let init = l
                .construct(class, &ctor, parent, class)?
                .context("EventObject constructor")?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(init),
                LocalGet(0),
                cast(class),
                LocalGet(2),
                store(class, fields[0]),
            ]);
            for (i, order) in [(1, I32LtS), (2, I32GtS)] {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(3),
                    LocalGet(4),
                    LocalGet(3),
                    LocalGet(4),
                    order,
                    Select,
                    store(class, fields[i]),
                ]);
            }
        } else {
            let i = match m.name.as_str() {
                "getType" => 0,
                "getIndex0" => 1,
                _ => 2,
            };
            field(class, fields[i], 0, &mut c);
        }
        c.push(End);
        return Ok(Body::new([], c));
    }
    if m.class == BASE {
        if m.name == "<init>" {
            c.push(End);
            return Ok(Body::new([], c));
        }
        let kind = FIRES
            .iter()
            .position(|&name| name == m.name)
            .context("list notification")?;
        let snapshot = l
            .virtual_call(
                class,
                &method(
                    BASE,
                    "getListDataListeners",
                    "()[Ljavax/swing/event/ListDataListener;",
                ),
                false,
            )?
            .0;
        let array = model_events::snapshot_storage(l, DATA_ARRAY)?;
        let event = l.allocate(class, DATA)?;
        let init = l
            .construct(class, &method(DATA, "<init>", EVENT_CTOR), event, event)?
            .context("ListDataEvent constructor")?;
        let notify = l
            .virtual_call(
                class,
                &method(
                    DATA_LISTENER,
                    CALLBACKS[kind],
                    "(Ljavax/swing/event/ListDataEvent;)V",
                ),
                true,
            )?
            .0;
        c.extend([
            LocalGet(0),
            Call(snapshot),
            LocalTee(4),
            cast(array),
            ArrayLen,
            I32Eqz,
            If(EMPTY),
            Return,
            End,
            l.new_object(event),
            LocalTee(5),
            LocalGet(1),
            I32Const(kind as i32),
            LocalGet(2),
            LocalGet(3),
            Call(init),
            Loop(EMPTY),
            LocalGet(4),
            cast(array),
            LocalGet(6),
            ArrayGet(array),
            LocalGet(5),
            Call(notify),
            LocalGet(6),
            I32Const(1),
            I32Add,
            LocalTee(6),
            LocalGet(4),
            cast(array),
            ArrayLen,
            I32LtU,
            BrIf(0),
            End,
            End,
        ]);
        return Ok(Body::new([PAYLOAD, PAYLOAD, ValType::I32], c));
    }
    let params = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let items = slot(l, class, m, &m.class, "items", "Ljava/util/Vector;")?;
    let selected = if m.class == COMBO {
        Some(slot(
            l,
            class,
            m,
            COMBO,
            "selectedObject",
            "Ljava/lang/Object;",
        )?)
    } else {
        None
    };
    let mut g = Model {
        l,
        class,
        items,
        selected,
        params,
        locals: vec![],
        c,
    };
    g.run(m)?;
    g.c.push(End);
    Ok(Body::new(g.locals, g.c))
}

struct Model<'a, R: Read + Seek> {
    l: &'a mut Linker<R>,
    class: u32,
    items: u32,
    selected: Option<u32>,
    params: u32,
    locals: Vec<ValType>,
    c: Vec<Op>,
}
impl<R: Read + Seek> Model<'_, R> {
    fn local(&mut self, ty: ValType) -> u32 {
        let n = self.params + self.locals.len() as u32;
        self.locals.push(ty);
        n
    }
    fn call(&mut self, owner: &str, name: &str, desc: &str) -> Result<()> {
        let id = self
            .l
            .virtual_call(self.class, &method(owner, name, desc), false)?
            .0;
        self.c.push(Call(id));
        Ok(())
    }
    fn vector(&mut self, name: &str, desc: &str, args: impl IntoIterator<Item = Op>) -> Result<()> {
        field(self.class, self.items, 0, &mut self.c);
        self.c.extend(args);
        self.call(VECTOR, name, desc)
    }
    fn size(&mut self) -> Result<()> {
        self.vector("size", "()I", [])
    }
    fn assign(&mut self, slot: u32, value: Op) {
        self.c.extend([
            LocalGet(0),
            cast(self.class),
            value,
            store(self.class, slot),
        ]);
    }
    fn transition(&mut self) {
        self.c.push(Call(self.l.import(Import::SwingList)));
    }
    fn notify(&mut self, edit: ListEdit, index: Op, before: Op) -> Result<()> {
        self.c.extend([I32Const(edit as i32), index, before]);
        self.size()?;
        self.transition();
        let kind = self.local(ValType::I32);
        let first = self.local(ValType::I32);
        let last = self.local(ValType::I32);
        self.c
            .extend([LocalSet(last), LocalSet(first), LocalSet(kind)]);
        for (n, fire) in FIRES.iter().enumerate() {
            self.c.extend([
                LocalGet(kind),
                I32Const(n as i32),
                I32Eq,
                If(EMPTY),
                LocalGet(0),
                LocalGet(0),
                LocalGet(first),
                LocalGet(last),
            ]);
            self.call(BASE, fire, FIRE_DESC)?;
            self.c.push(End);
        }
        Ok(())
    }
    fn init(&mut self, desc: &str) -> Result<()> {
        if desc == "(Ljava/util/Vector;)V" {
            nonnull(1, self.l, &mut self.c);
            self.assign(self.items, LocalGet(1));
        } else {
            let vector = self.l.allocate(self.class, VECTOR)?;
            let init = self
                .l
                .construct(self.class, &method(VECTOR, "<init>", "()V"), vector, vector)?
                .context("Vector constructor")?;
            let tmp = self.local(PAYLOAD);
            self.c
                .extend([self.l.new_object(vector), LocalTee(tmp), Call(init)]);
            self.assign(self.items, LocalGet(tmp));
            if desc == "([Ljava/lang/Object;)V" {
                nonnull(1, self.l, &mut self.c);
                let i = self.local(ValType::I32);
                // Java accepts any reference array here, including String[].
                self.l.classes.load("[Ljava/lang/Object;")?;
                let array = self
                    .l
                    .classes
                    .reference_array()
                    .context("combo box input array")?;
                self.c.extend([
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(i),
                    LocalGet(1),
                    cast(array),
                    ArrayLen,
                    I32GeU,
                    BrIf(1),
                ]);
                self.vector(
                    "addElement",
                    PUT,
                    [LocalGet(1), cast(array), LocalGet(i), ArrayGet(array)],
                )?;
                self.c.extend([
                    LocalGet(i),
                    I32Const(1),
                    I32Add,
                    LocalSet(i),
                    Br(0),
                    End,
                    End,
                ]);
            }
        }
        if let Some(selected) = self.selected {
            self.size()?;
            self.c.extend([If(EMPTY), LocalGet(0), cast(self.class)]);
            self.vector("elementAt", GET, [I32Const(0)])?;
            self.c.extend([store(self.class, selected), End]);
        }
        Ok(())
    }
    fn select(&mut self, selected: u32) -> Result<()> {
        let current = self.local(PAYLOAD);
        field(self.class, selected, 0, &mut self.c);
        self.c.extend([
            LocalTee(current),
            RefIsNull,
            If(EMPTY),
            LocalGet(1),
            RefIsNull,
            If(EMPTY),
            Return,
            End,
            Else,
            LocalGet(current),
            LocalGet(1),
        ]);
        self.call("java/lang/Object", "equals", "(Ljava/lang/Object;)Z")?;
        self.c.extend([If(EMPTY), Return, End, End]);
        self.assign(selected, LocalGet(1));
        self.notify(ListEdit::Selection, I32Const(0), I32Const(0))
    }
    fn choose(&mut self) -> Result<()> {
        let index = self.local(ValType::I32);
        self.transition();
        self.c.extend([
            Drop,
            Drop,
            LocalTee(index),
            I32Const(-2),
            I32Ne,
            If(EMPTY),
            LocalGet(0),
            LocalGet(0),
            LocalGet(index),
        ]);
        self.call(COMBO, "getElementAt", GET)?;
        self.call(COMBO, "setSelectedItem", PUT)?;
        self.c.push(End);
        Ok(())
    }
    fn run(&mut self, m: &MethodRef) -> Result<()> {
        let name = m.name.as_str();
        let args = 1..self.params;
        match name {
            "<init>" => return self.init(&m.descriptor),
            "getSelectedItem" => field(self.class, self.selected.unwrap(), 0, &mut self.c),
            "setSelectedItem" => return self.select(self.selected.unwrap()),
            "getSize" | "size" => self.size()?,
            "get" | "getElementAt" => {
                if self.selected.is_some() {
                    self.c
                        .extend([LocalGet(1), I32Const(0), I32LtS, LocalGet(1)]);
                    self.size()?;
                    self.c
                        .extend([I32GeS, I32Or, If(EMPTY), RefNull(NULL_REF), Return, End]);
                }
                self.vector("elementAt", GET, [LocalGet(1)])?;
            }
            "getIndexOf" => self.vector("indexOf", "(Ljava/lang/Object;)I", [LocalGet(1)])?,
            "removeElement" if self.selected.is_some() => {
                let index = self.local(ValType::I32);
                self.vector("indexOf", "(Ljava/lang/Object;)I", [LocalGet(1)])?;
                self.c.extend([
                    LocalTee(index),
                    I32Const(0),
                    I32GeS,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(index),
                ]);
                self.call(COMBO, "removeElementAt", "(I)V")?;
                self.c.push(End);
            }
            "set" | "setElementAt" | "add" | "addElement" | "insertElementAt" | "addAll"
            | "remove" | "removeElement" | "removeElementAt" | "removeAllElements" | "clear"
            | "removeRange" | "setSize" => self.edit(m)?,
            _ => self.vector(name, &m.descriptor, args.map(LocalGet))?,
        }
        Ok(())
    }
    fn edit(&mut self, m: &MethodRef) -> Result<()> {
        let before = self.local(ValType::I32);
        self.size()?;
        self.c.push(LocalSet(before));
        let mut edit = ListEdit::Splice;
        let mut result = None;
        let index = match m.name.as_str() {
            "addElement" => {
                self.vector("addElement", PUT, [LocalGet(1)])?;
                LocalGet(before)
            }
            "insertElementAt" | "add" => {
                let (item, index) = if m.name == "add" { (2, 1) } else { (1, 2) };
                self.vector("insertElementAt", INSERT, [LocalGet(item), LocalGet(index)])?;
                LocalGet(index)
            }
            "set" | "setElementAt" => {
                let (item, index) = if m.name == "set" { (2, 1) } else { (1, 2) };
                if m.name == "set" {
                    self.vector("elementAt", GET, [LocalGet(index)])?;
                    result = Some(self.local(PAYLOAD));
                    self.c.push(LocalSet(result.unwrap()));
                }
                self.vector("setElementAt", INSERT, [LocalGet(item), LocalGet(index)])?;
                edit = ListEdit::Replace;
                LocalGet(index)
            }
            "setSize" => {
                self.vector("setSize", "(I)V", [LocalGet(1)])?;
                edit = ListEdit::Resize;
                I32Const(0)
            }
            "remove" | "removeElementAt" => {
                if let Some(selected) = self.selected {
                    self.c.extend([LocalGet(0), LocalGet(1)]);
                    self.call(COMBO, "getElementAt", GET)?;
                    field(self.class, selected, 0, &mut self.c);
                    self.c.extend([
                        RefEq,
                        If(EMPTY),
                        I32Const(ListEdit::BeforeRemoval as i32),
                        LocalGet(1),
                        LocalGet(before),
                        I32Const(0),
                    ]);
                    self.choose()?;
                    self.c.push(End);
                } else if m.name == "remove" {
                    self.vector("elementAt", GET, [LocalGet(1)])?;
                    result = Some(self.local(PAYLOAD));
                    self.c.push(LocalSet(result.unwrap()));
                }
                self.vector("removeElementAt", "(I)V", [LocalGet(1)])?;
                LocalGet(1)
            }
            "removeElement" => {
                let index = self.local(ValType::I32);
                self.vector("indexOf", "(Ljava/lang/Object;)I", [LocalGet(1)])?;
                self.c.push(LocalSet(index));
                self.vector("removeElement", "(Ljava/lang/Object;)Z", [LocalGet(1)])?;
                result = Some(self.local(ValType::I32));
                self.c.push(LocalSet(result.unwrap()));
                LocalGet(index)
            }
            "removeAllElements" | "clear" => {
                self.vector("removeAllElements", "()V", [])?;
                if let Some(selected) = self.selected {
                    self.assign(selected, RefNull(NULL_REF));
                }
                I32Const(0)
            }
            "removeRange" => {
                let i = self.local(ValType::I32);
                self.c.extend([LocalGet(1), LocalGet(2), I32GtS, If(EMPTY)]);
                throw(Builtin::IllegalArgumentException, self.l, &mut self.c);
                self.c.extend([End, LocalGet(2), LocalSet(i), Loop(EMPTY)]);
                self.vector("removeElementAt", "(I)V", [LocalGet(i)])?;
                self.c.extend([
                    LocalGet(i),
                    I32Const(1),
                    I32Sub,
                    LocalTee(i),
                    LocalGet(1),
                    I32GeS,
                    BrIf(0),
                    End,
                ]);
                LocalGet(1)
            }
            "addAll" => {
                let indexed = self.params == 3;
                let desc = if indexed {
                    "(ILjava/util/Collection;)Z"
                } else {
                    "(Ljava/util/Collection;)Z"
                };
                self.vector("addAll", desc, (1..self.params).map(LocalGet))?;
                self.c.push(Drop);
                LocalGet(if indexed { 1 } else { before })
            }
            _ => bail!("unknown list edit"),
        };
        self.notify(edit, index, LocalGet(before))?;
        if let Some(selected) = self.selected
            && m.name == "addElement"
        {
            self.c.push(I32Const(ListEdit::AfterAppend as i32));
            field(self.class, selected, 0, &mut self.c);
            self.c.extend([
                RefIsNull,
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                I32And,
                LocalGet(before),
            ]);
            self.size()?;
            self.choose()?;
        }
        if let Some(r) = result {
            self.c.push(LocalGet(r));
        }
        Ok(())
    }
}
