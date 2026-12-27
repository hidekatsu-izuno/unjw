//! Servlet persistence is emitted in the same Wasm image as the selected
//! Template. No host-side DB connection or Java serialization is involved.
mod attributes;
use super::*;
use crate::java::classfile::FieldRef;
use W::*;

const E: BlockType = BlockType::Empty;
const NIL: W<'static> = RefNull(NULL_REF);
const STR: &str = "java/lang/String";
const SESSION: &str = "jakarta/servlet/http/HttpSession";
const REQUEST: &str = "jakarta/servlet/http/HttpServletRequest";
const TEMPLATE: &str = "jakarta/nosql/Template";
const SET: &str = "java/util/HashSet";
const TEXT: &str = "Ljava/lang/String;";

struct Binding<'a, R: Read + Seek> {
    l: &'a mut Linker<R>,
    method: &'a MethodRef,
    class: u32,
    c: Vec<W<'static>>,
}

pub(in crate::wasm::bytecode) fn native<R: Read + Seek>(
    method: &MethodRef,
    class: u32,
    l: &mut Linker<R>,
) -> Result<Option<Body>> {
    if !matches!(method.class.as_str(), LISTENER | SNAPSHOT) {
        return Ok(None);
    }
    let mut b = Binding {
        l,
        method,
        class,
        c: vec![],
    };
    let locals = match (method.class.as_str(), method.name.as_str()) {
        (LISTENER, "load") => b.load()?,
        (LISTENER, "requestDestroyed") => b.touch()?,
        (LISTENER, "save") => b.save()?,
        (LISTENER, "remove") => b.remove(false)?,
        (LISTENER, "sessionDestroyed") => b.remove(true)?,
        (LISTENER, "stopping") => {
            b.start_set(0, LISTENER, "stopping", "Z")?;
            b.c.push(I32Const(1));
            b.finish_set(LISTENER, "stopping", "Z")?;
            vec![]
        }
        (SNAPSHOT, "apply") => b.apply()?,
        (SNAPSHOT, name @ ("creationTime" | "accessTime" | "timeout")) => {
            let (field, desc) = match name {
                "creationTime" => ("created", "J"),
                "accessTime" => ("accessed", "J"),
                _ => ("interval", "I"),
            };
            b.get(0, SNAPSHOT, field, desc)?;
            vec![]
        }
        _ => return Ok(None),
    };
    b.c.push(End);
    Ok(Some(Body::new(locals, b.c)))
}

impl<R: Read + Seek> Binding<'_, R> {
    fn call(&mut self, owner: &str, name: &str, desc: &str) -> Result<()> {
        let target = MethodRef {
            class: owner.into(),
            name: name.into(),
            descriptor: desc.into(),
        };
        let id = self.l.classes.load(owner)?;
        let f = self
            .l
            .virtual_call(self.class, &target, self.l.classes.is_interface(id))?
            .0;
        self.c.push(Call(f));
        Ok(())
    }
    fn static_call(&mut self, owner: &str, name: &str, desc: &str) -> Result<()> {
        let target = MethodRef {
            class: owner.into(),
            name: name.into(),
            descriptor: desc.into(),
        };
        let f = self.l.call(self.class, &target, false)?;
        let id = self.l.classes.load(owner)?;
        self.c.extend([Call(self.l.initialize(id)), Call(f)]);
        Ok(())
    }
    fn literal(&mut self, s: &str) {
        self.c.push(Call(
            self.l
                .string_literal(&s.encode_utf16().collect::<Vec<_>>())
                .1,
        ));
    }
    fn create(&mut self, owner: &str, local: u32) -> Result<()> {
        let id = self.l.allocate(self.class, owner)?;
        let init = MethodRef {
            class: owner.into(),
            name: "<init>".into(),
            descriptor: "()V".into(),
        };
        let f = self
            .l
            .construct(self.class, &init, id, id)?
            .ok_or_else(|| anyhow::anyhow!("missing {owner} constructor"))?;
        self.c.extend([
            Call(self.l.initialize(id)),
            self.l.new_object(id),
            LocalTee(local),
            Call(f),
        ]);
        Ok(())
    }
    fn slot(&mut self, owner: &str, name: &str, desc: &str, write: bool) -> Result<(u32, u32)> {
        let field = FieldRef {
            class: owner.into(),
            name: name.into(),
            descriptor: desc.into(),
        };
        let slot = self
            .l
            .field(self.class, self.method, &field, false, write)?;
        Ok((slot.owner, slot.index))
    }
    fn get(&mut self, local: u32, owner: &str, name: &str, desc: &str) -> Result<()> {
        let (id, index) = self.slot(owner, name, desc, false)?;
        self.c.extend(emit::get(id, index, local));
        Ok(())
    }
    fn start_set(&mut self, local: u32, owner: &str, name: &str, desc: &str) -> Result<()> {
        let (id, _) = self.slot(owner, name, desc, true)?;
        self.c.extend([LocalGet(local), emit::cast(id)]);
        Ok(())
    }
    fn finish_set(&mut self, owner: &str, name: &str, desc: &str) -> Result<()> {
        let (id, index) = self.slot(owner, name, desc, true)?;
        self.c.push(emit::set(id, index));
        Ok(())
    }
    fn template(&mut self) -> Result<()> {
        self.get(0, LISTENER, "template", "Ljakarta/nosql/Template;")
    }
    fn key(&mut self, id: u32, key: u32) -> Result<()> {
        self.get(0, LISTENER, "prefix", TEXT)?;
        self.c.push(LocalGet(id));
        self.call(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;")?;
        self.c.push(LocalSet(key));
        Ok(())
    }
    fn query(&mut self, key: u32, delete: bool) -> Result<()> {
        self.template()?;
        let row = self.l.classes.load(SNAPSHOT)?;
        self.c
            .extend([Call(self.l.class_mirror(row).1), LocalGet(key)]);
        if delete {
            self.call(TEMPLATE, "delete", "(Ljava/lang/Class;Ljava/lang/Object;)V")
        } else {
            self.call(
                TEMPLATE,
                "find",
                "(Ljava/lang/Class;Ljava/lang/Object;)Ljava/util/Optional;",
            )
        }
    }
    fn remove(&mut self, event: bool) -> Result<Vec<ValType>> {
        // Invalidation announces sessionDestroyed after the successful delete.
        // Consume that notification once. Expiry still needs a delete of its own.
        const ID: u32 = 3;
        const KEY: u32 = 4;
        const REMOVED: u32 = 5;
        self.c.push(LocalGet(1));
        if event {
            self.call(
                "jakarta/servlet/http/HttpSessionEvent",
                "getSession",
                "()Ljakarta/servlet/http/HttpSession;",
            )?;
        }
        self.call(SESSION, "getId", "()Ljava/lang/String;")?;
        self.c.push(LocalSet(ID));
        self.get(0, LISTENER, "removed", "Ljava/util/HashSet;")?;
        self.c.push(LocalSet(REMOVED));
        if event {
            self.get(0, LISTENER, "stopping", "Z")?;
            self.c.extend([
                If(E),
                Return,
                End,
                LocalGet(REMOVED),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(REMOVED),
                LocalGet(ID),
            ]);
            self.call(SET, "remove", "(Ljava/lang/Object;)Z")?;
            self.c.extend([If(E), Return, End, End]);
        }
        self.key(ID, KEY)?;
        self.query(KEY, true)?;
        if !event {
            self.c
                .extend([LocalGet(2), If(E), LocalGet(REMOVED), RefIsNull, If(E)]);
            self.create(SET, REMOVED)?;
            self.start_set(0, LISTENER, "removed", "Ljava/util/HashSet;")?;
            self.c.push(LocalGet(REMOVED));
            self.finish_set(LISTENER, "removed", "Ljava/util/HashSet;")?;
            self.c.extend([End, LocalGet(REMOVED), LocalGet(ID)]);
            self.call(SET, "add", "(Ljava/lang/Object;)Z")?;
            self.c.extend([Drop, End]);
        }
        Ok(vec![PAYLOAD; if event { 4 } else { 3 }])
    }
    // A read-only request extends the inactivity deadline. Never recreate a
    // deleted record or replace its attributes with a cached copy here.
    fn touch(&mut self) -> Result<Vec<ValType>> {
        const S: u32 = 2;
        const KEY: u32 = 3;
        const ROW: u32 = 4;
        self.c.push(LocalGet(1));
        self.call(
            "jakarta/servlet/ServletRequestEvent",
            "getServletRequest",
            "()Ljakarta/servlet/ServletRequest;",
        )?;
        self.c.push(I32Const(0));
        self.call(
            REQUEST,
            "getSession",
            "(Z)Ljakarta/servlet/http/HttpSession;",
        )?;
        self.c
            .extend([LocalTee(S), RefIsNull, If(E), Return, End, LocalGet(S)]);
        let session = self.l.builtin_instance(Builtin::Servlet(Class::SessionImpl));
        self.c.extend([
            emit::cast(session),
            StructGet { struct_type_index: session, field_index: abi::SESSION_HANDLE_FIELD },
            I32Const(abi::SESSION_STORE_NEEDS_TOUCH),
            I32Const(0),
            Call(self.l.import(Import::ServletSessionState)),
            I64Eqz, If(E), Return, End,
            LocalGet(S),
        ]);
        self.call(SESSION, "getId", "()Ljava/lang/String;")?;
        self.c.push(LocalSet(KEY));
        self.key(KEY, KEY)?;
        self.query(KEY, false)?;
        self.c.push(NIL);
        self.call("java/util/Optional", "orElse", "(Ljava/lang/Object;)Ljava/lang/Object;")?;
        self.c.extend([LocalTee(ROW), RefIsNull, If(E), Return, End]);
        let ty = self.l.classes.load(SNAPSHOT)?;
        self.c.push(LocalGet(ROW));
        self.l.checked_cast(ty, 5, &mut self.c);
        self.c.push(LocalSet(ROW));
        self.start_set(ROW, SNAPSHOT, "accessed", "J")?;
        self.c.push(LocalGet(S));
        self.call(SESSION, "getLastAccessedTime", "()J")?;
        self.finish_set(SNAPSHOT, "accessed", "J")?;
        self.start_set(ROW, SNAPSHOT, "saved", "J")?;
        self.static_call("java/lang/System", "currentTimeMillis", "()J")?;
        self.finish_set(SNAPSHOT, "saved", "J")?;
        self.template()?;
        self.c.push(LocalGet(ROW));
        self.call(TEMPLATE, "update", "(Ljava/lang/Object;)Ljava/lang/Object;")?;
        self.c.push(Drop);
        Ok(vec![PAYLOAD; 4])
    }

    fn save(&mut self) -> Result<Vec<ValType>> {
        const S: u32 = 1;
        const KEY: u32 = 3;
        const ROW: u32 = 4;
        self.c.push(LocalGet(S));
        self.call(SESSION, "getId", "()Ljava/lang/String;")?;
        self.c.push(LocalSet(KEY));
        self.key(KEY, KEY)?;
        self.create(SNAPSHOT, ROW)?;
        self.start_set(ROW, SNAPSHOT, "key", TEXT)?;
        self.c.push(LocalGet(KEY));
        self.finish_set(SNAPSHOT, "key", TEXT)?;
        for (field, method, desc) in [
            ("created", "getCreationTime", "J"),
            ("accessed", "getLastAccessedTime", "J"),
            ("interval", "getMaxInactiveInterval", "I"),
        ] {
            self.start_set(ROW, SNAPSHOT, field, desc)?;
            self.c.push(LocalGet(S));
            self.call(SESSION, method, &format!("(){desc}"))?;
            self.finish_set(SNAPSHOT, field, desc)?;
        }
        self.start_set(ROW, SNAPSHOT, "saved", "J")?;
        self.static_call("java/lang/System", "currentTimeMillis", "()J")?;
        self.finish_set(SNAPSHOT, "saved", "J")?;
        let locals = self.capture(S, ROW)?;
        self.query(KEY, false)?;
        self.call("java/util/Optional", "isPresent", "()Z")?;
        self.c.push(If(E));
        for op in ["update", "insert"] {
            if op == "insert" {
                self.c.push(Else);
            }
            self.template()?;
            self.c.push(LocalGet(ROW));
            self.call(TEMPLATE, op, "(Ljava/lang/Object;)Ljava/lang/Object;")?;
            self.c.push(Drop);
        }
        self.c.push(End);
        Ok(locals)
    }
    fn load(&mut self) -> Result<Vec<ValType>> {
        const ID: u32 = 2;
        const KEY: u32 = 3;
        const ROW: u32 = 4;
        const DATA: u32 = 5;
        const INDEX: u32 = 6;
        const CH: u32 = 7;
        const NOW: u32 = 8;
        self.c.push(LocalGet(1));
        self.call(REQUEST, "isRequestedSessionIdValid", "()Z")?;
        self.c.extend([If(E), NIL, Return, End, LocalGet(1)]);
        self.call(REQUEST, "getRequestedSessionId", "()Ljava/lang/String;")?;
        self.c.extend([
            LocalTee(ID),
            RefIsNull,
            If(E),
            NIL,
            Return,
            End,
            LocalGet(ID),
        ]);
        self.call(STR, "length", "()I")?;
        self.c.extend([
            I32Const(32),
            I32Ne,
            If(E),
            NIL,
            Return,
            End,
            Loop(E),
            LocalGet(ID),
            LocalGet(INDEX),
        ]);
        self.call(STR, "charAt", "(I)C")?;
        self.c.extend([
            LocalTee(CH),
            I32Const(48),
            I32Sub,
            I32Const(9),
            I32GtU,
            LocalGet(CH),
            I32Const(97),
            I32Sub,
            I32Const(5),
            I32GtU,
            I32And,
            If(E),
            NIL,
            Return,
            End,
            LocalGet(INDEX),
            I32Const(1),
            I32Add,
            LocalTee(INDEX),
            I32Const(32),
            I32LtU,
            BrIf(0),
            End,
        ]);
        self.key(ID, KEY)?;
        self.query(KEY, false)?;
        self.c.push(NIL);
        self.call(
            "java/util/Optional",
            "orElse",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
        )?;
        self.c
            .extend([LocalTee(ROW), RefIsNull, If(E), NIL, Return, End]);
        let ty = self.l.classes.load(SNAPSHOT)?;
        self.c.push(LocalGet(ROW));
        self.l.checked_cast(ty, DATA, &mut self.c);
        self.c.push(LocalSet(ROW));
        self.static_call("java/lang/System", "currentTimeMillis", "()J")?;
        self.c.extend([LocalSet(NOW), Block(E), LocalGet(KEY)]);
        self.get(ROW, SNAPSHOT, "key", TEXT)?;
        self.call(STR, "equals", "(Ljava/lang/Object;)Z")?;
        self.c.extend([I32Eqz, BrIf(0), I64Const(0)]);
        // A negative or out-of-order timestamp is an invalid record.
        for field in ["created", "accessed", "saved"] {
            self.get(ROW, SNAPSHOT, field, "J")?;
            self.c.extend([I64GtS, BrIf(0)]);
            self.get(ROW, SNAPSHOT, field, "J")?;
        }
        // Clock rollback can put a valid snapshot ahead of this server.
        // Fail before session creation and outside the deletion path. Only
        // subtract once 0 <= saved <= now, even for untrusted i64 values.
        self.c.extend([LocalGet(NOW), I64GtS, If(E)]);
        let message = crate::wasm::bytecode::concat::word(
            "Session store timestamp is ahead of the server clock",
            self.l,
        );
        exceptions::throw_new_with_message(
            self.l.exception(Builtin::IllegalStateException),
            Call(message),
            &mut self.c,
        );
        self.c.push(End);
        self.get(ROW, SNAPSHOT, "interval", "I")?;
        self.c.extend([I32Const(0), I32GtS, If(E), LocalGet(NOW)]);
        self.get(ROW, SNAPSHOT, "saved", "J")?;
        self.c.push(I64Sub);
        self.get(ROW, SNAPSHOT, "interval", "I")?;
        self.c
            .extend([I64ExtendI32S, I64Const(1000), I64Mul, I64GeS, BrIf(1), End]);
        self.get(ROW, SNAPSHOT, "attributes", TEXT)?;
        self.c
            .extend([LocalTee(DATA), RefIsNull, BrIf(0), LocalGet(DATA)]);
        self.literal("1;");
        self.call(STR, "startsWith", "(Ljava/lang/String;)Z")?;
        self.c.extend([I32Eqz, BrIf(0)]);
        self.validate(DATA)?;
        self.c.extend([LocalGet(ROW), Return, End]);
        self.query(KEY, true)?;
        self.c.push(NIL);
        let mut locals = vec![PAYLOAD; 4];
        locals.extend([ValType::I32, ValType::I32, ValType::I64]);
        locals.extend([ValType::I32; 6]);
        Ok(locals)
    }
}
