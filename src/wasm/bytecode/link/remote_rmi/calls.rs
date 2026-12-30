//! Translate the endpoint's typed actions to application callbacks. Authentication
//! stays in the guest. A subject or a nested query is never deserialized here.
use super::*;
const VMID: &str = "java/rmi/dgc/VMID";
const LEASE: &str = "java/rmi/dgc/Lease";
const MARSHALLED: &str = "java/rmi/MarshalledObject";
const BEANS: &str = "javax/management/MBeanServerConnection";
const UNSUPPORTED: &str = "java/lang/UnsupportedOperationException";

impl<R: Read + Seek> Guest<'_, R> {
    fn read_object(&mut self, input: u32, ty: &str) -> Result<u32> {
        let value = self.object();
        self.call(
            OBJECT_IN,
            "readObject",
            "()Ljava/lang/Object;",
            [get(input)],
        )?;
        if !ty.is_empty() {
            self.check(ty)?;
        }
        self.c.push(LocalSet(value));
        Ok(value)
    }
    fn case(&mut self, action: u32, kind: Action) {
        self.c
            .extend([get(action), I32Const(kind as i32), I32Eq, If(EMPTY)]);
    }
    pub(super) fn dispatch(&mut self, source: u32, output: u32) -> Result<()> {
        let value = self.object();
        let failed = self.int();
        let action = self.int();
        self.c
            .extend([null(), LocalSet(value), I32Const(0), LocalSet(failed)]);
        self.begin_try();
        let input = self.new(INPUT, IN_CTOR, [get(source)])?;
        let input_class = self.l.classes.load(INPUT)?;
        let field_index = self.slot(INPUT, "handle")?;
        self.c.extend([get(input), cast(input_class)]);
        self.read("handle")?;
        self.c.push(StructSet {
            struct_type_index: input_class,
            field_index,
        });
        self.call(
            OBJECT_IN,
            "setObjectInputFilter",
            "(Ljava/io/ObjectInputFilter;)V",
            [get(input), get(input)],
        )?;
        let header = self.array("[B", 34)?;
        self.call(OBJECT_IN, "readFully", "([B)V", [get(input), get(header)])?;
        let result = self.step(event::CALL_HEADER, Some(header))?;
        self.c.extend([
            get(result),
            LocalSet(action),
            Block(EMPTY),
            get(action),
            I32Const(0),
            I32LtS,
            BrIf(0),
        ]);
        self.case(action, Action::List);
        let list = self.array("[Ljava/lang/String;", 1)?;
        let array = self.l.classes.load("[Ljava/lang/String;")?;
        let name = self.literal("jmxrmi");
        self.c.extend([
            get(list),
            cast(array),
            I32Const(0),
            name,
            ArraySet(array),
            get(list),
            LocalSet(value),
            Br(1),
            End,
        ]);

        self.case(action, Action::Lookup);
        let key = self.read_object(input, "java/lang/String")?;
        nonnull(key, self.l, &mut self.c);
        let (sink, record) = self.record()?;
        self.call(
            DATA_OUT,
            "writeUTF",
            "(Ljava/lang/String;)V",
            [get(record), get(key)],
        )?;
        let data = self.bytes(sink)?;
        let reply = self.step(event::RESOLVE, Some(data))?;
        self.c.extend([get(reply), LocalSet(action)]);
        self.case(action, Action::NotBound);
        self.fail("java/rmi/NotBoundException", "")?;
        self.c.extend([End, Br(1), End]);

        self.case(action, Action::Authenticate);
        let credentials = self.read_object(input, "")?;
        self.read("authenticator")?;
        self.call(
            "javax/management/remote/JMXAuthenticator",
            "authenticate",
            "(Ljava/lang/Object;)Ljavax/security/auth/Subject;",
            [get(credentials)],
        )?;
        self.c.extend([RefIsNull, If(EMPTY)]);
        self.fail("java/lang/SecurityException", "Authentication failed")?;
        self.c.push(End);
        let (sink, record) = self.record()?;
        self.write_id(record)?;
        let data = self.bytes(sink)?;
        let answer = self.step(event::AUTHENTICATED, Some(data))?;
        self.c.extend([get(answer), LocalSet(action), Br(1), End]);

        self.leases(input, action, value)?;
        for (kind, ty, message) in [
            (
                Action::ReadOnly,
                "java/rmi/AccessException",
                "Read-only registry",
            ),
            (
                Action::Unknown,
                "java/rmi/UnmarshalException",
                "Unknown JRMP operation",
            ),
            (
                Action::Expired,
                "java/rmi/NoSuchObjectException",
                "No such connection",
            ),
        ] {
            self.case(action, kind);
            self.fail(ty, message)?;
            self.c.push(End);
        }
        self.beans(input, action, value)?;
        self.fail(UNSUPPORTED, "Unsupported JMX operation")?;
        self.c.push(End);
        let error = self.catch("java/lang/Exception")?;
        self.c.extend([
            get(error),
            LocalSet(value),
            I32Const(1),
            LocalSet(failed),
            End,
            get(failed),
            I32Eqz,
            get(action),
            I32Const(0),
            I32LtS,
            I32And,
            If(EMPTY),
        ]);
        self.packet(output, action)?;
        self.c.push(Else);
        let length = self.int();
        self.c.extend([get(failed), If(EMPTY)]);
        self.request(event::FAILURE, None)?;
        self.c.extend([LocalSet(length), Else]);
        self.request(event::SUCCESS, None)?;
        self.c.extend([LocalSet(length), End, get(output)]);
        self.read("reply")?;
        let bytes = self.l.classes.load("[B")?;
        self.c.extend([cast(bytes), I32Const(0), ArrayGetU(bytes)]);
        self.invoke(DATA_OUT, "write", "(I)V")?;
        let out = self.new(OUTPUT, OUT_CTOR, [get(output)])?;
        self.c.push(get(out));
        self.read("reply")?;
        self.c
            .extend([I32Const(1), get(length), I32Const(1), I32Sub]);
        self.invoke(OBJECT_OUT, "write", "([BII)V")?;
        self.call(
            OBJECT_OUT,
            "writeObject",
            "(Ljava/lang/Object;)V",
            [get(out), get(value)],
        )?;
        self.call(OBJECT_OUT, "flush", "()V", [get(out)])?;
        self.c.push(End);
        Ok(())
    }

    fn leases(&mut self, input: u32, action: u32, value: u32) -> Result<()> {
        let clean = self.int();
        self.c.extend([
            get(action),
            I32Const(Action::Clean as i32),
            I32Eq,
            LocalTee(clean),
            get(action),
            I32Const(Action::Dirty as i32),
            I32Eq,
            I32Or,
            If(EMPTY),
        ]);
        let ty = "[Ljava/rmi/server/ObjID;";
        let ids = self.read_object(input, ty)?;
        nonnull(ids, self.l, &mut self.c);
        let array = self.l.classes.load(ty)?;
        let (sink, record) = self.record()?;
        self.call(OBJECT_IN, "readLong", "()J", [get(record), get(input)])?;
        self.invoke(DATA_OUT, "writeLong", "(J)V")?;
        let owner = self.object();
        self.c.extend([get(clean), If(EMPTY)]);
        let vm = self.read_object(input, VMID)?;
        nonnull(vm, self.l, &mut self.c);
        self.c.extend([get(vm), LocalSet(owner)]);
        self.call(OBJECT_IN, "readBoolean", "()Z", [get(record), get(input)])?;
        self.invoke(DATA_OUT, "writeBoolean", "(Z)V")?;
        self.c.push(Else);
        let lease = self.read_object(input, LEASE)?;
        nonnull(lease, self.l, &mut self.c);
        self.call(LEASE, "getVMID", "()Ljava/rmi/dgc/VMID;", [get(lease)])?;
        self.c.extend([LocalTee(owner), RefIsNull, If(EMPTY)]);
        let vm = self.new(VMID, "()V", [])?;
        self.c.extend([get(vm), LocalSet(owner), End]);
        self.call(DATA_OUT, "writeBoolean", "(Z)V", [get(record), I32Const(0)])?;
        self.c.push(End);
        self.call(
            VMID,
            "toString",
            "()Ljava/lang/String;",
            [get(record), get(owner)],
        )?;
        self.invoke(DATA_OUT, "writeUTF", "(Ljava/lang/String;)V")?;
        let index = self.int();
        let id = self.object();
        self.c.extend([
            I32Const(0),
            LocalSet(index),
            Block(EMPTY),
            Loop(EMPTY),
            get(index),
            get(ids),
            cast(array),
            ArrayLen,
            I32GeU,
            BrIf(1),
            get(ids),
            cast(array),
            get(index),
            ArrayGet(array),
            LocalSet(id),
        ]);
        nonnull(id, self.l, &mut self.c);
        self.call(
            OBJ_ID,
            "write",
            "(Ljava/io/ObjectOutput;)V",
            [get(id), get(record)],
        )?;
        self.c.extend([
            get(index),
            I32Const(1),
            I32Add,
            LocalSet(index),
            Br(0),
            End,
            End,
        ]);
        let data = self.bytes(sink)?;
        self.c.extend([get(clean), If(EMPTY)]);
        self.step(event::RELEASE, Some(data))?;
        let answer = self.step(event::NO_VALUE, None)?;
        self.c.extend([get(answer), LocalSet(action), Else]);
        let term = self.step(event::RENEW, Some(data))?;
        let lease = self.new(
            LEASE,
            "(Ljava/rmi/dgc/VMID;J)V",
            [get(owner), get(term), I64ExtendI32S],
        )?;
        self.c
            .extend([get(lease), LocalSet(value), End, Br(1), End]);
        Ok(())
    }

    fn beans(&mut self, input: u32, action: u32, value: u32) -> Result<()> {
        use binding::Argument;
        for m in binding::bean_methods() {
            self.case(action, m.action);
            let mut args = vec![];
            if m.arguments != Argument::None {
                let name = self.read_object(input, "javax/management/ObjectName")?;
                args.push(get(name));
            }
            match m.arguments {
                Argument::Text => args.push(get(self.read_object(input, "java/lang/String")?)),
                Argument::Names => args.push(get(self.read_object(input, "[Ljava/lang/String;")?)),
                Argument::EmptyQuery => {
                    let query = self.read_object(input, MARSHALLED)?;
                    self.c.extend([get(query), RefIsNull, I32Eqz, If(EMPTY)]);
                    let empty = self.new(MARSHALLED, "(Ljava/lang/Object;)V", [null()])?;
                    self.call(
                        MARSHALLED,
                        "equals",
                        "(Ljava/lang/Object;)Z",
                        [get(empty), get(query)],
                    )?;
                    self.c.extend([I32Eqz, If(EMPTY)]);
                    self.fail(UNSUPPORTED, "QueryExp")?;
                    self.c.extend([End, End]);
                    args.push(null());
                }
                _ => {}
            }
            let subject = self.read_object(input, "")?;
            self.c.extend([get(subject), RefIsNull, I32Eqz, If(EMPTY)]);
            self.fail(UNSUPPORTED, "Subject delegation")?;
            self.c.push(End);
            self.read("beans")?;
            self.call(BEANS, m.name, m.descriptor, args)?;
            if m.descriptor.ends_with(")Z") {
                let boolean = self.int();
                self.c.push(LocalSet(boolean));
                let data = self.single_byte(get(boolean))?;
                let answer = self.step(event::BOOLEAN, Some(data))?;
                self.c.extend([get(answer), LocalSet(action)]);
            } else {
                self.c.push(LocalSet(value));
            }
            self.c.extend([Br(1), End]);
        }
        Ok(())
    }
}
