//! Java serialization hooks. Only the classes permitted by the Rust endpoint
//! can be resolved. No app loader lookup or dynamic proxy resolution.
use super::*;

impl<R: Read + Seek> Guest<'_, R> {
    pub(super) fn stream_hook(&mut self) -> Result<()> {
        match self.m.name.as_str() {
            "<init>" => {
                let base = match self.m.class.as_str() {
                    RECORD => DATA_OUT,
                    INPUT => OBJECT_IN,
                    _ => OBJECT_OUT,
                };
                let parent = self.l.classes.load(base)?;
                let init = self
                    .l
                    .construct(
                        self.class,
                        &method(base, "<init>", &self.m.descriptor),
                        parent,
                        self.class,
                    )?
                    .context("object stream constructor")?;
                self.c.extend([get(0), get(1), Call(init)]);
            }
            "annotateClass" => self.call(
                OBJECT_OUT,
                "writeObject",
                "(Ljava/lang/Object;)V",
                [get(0), null()],
            )?,
            "writeObject" => self.fail("java/io/NotSerializableException", "")?,
            "resolveProxyClass" => {
                self.fail("java/io/InvalidClassException", "Unsupported proxy")?
            }
            "resolveClass" => {
                let key = self.object();
                self.call(
                    "java/io/ObjectStreamClass",
                    "getName",
                    "()Ljava/lang/String;",
                    [get(1)],
                )?;
                self.c.push(LocalSet(key));
                for &name in binding::CLASSES {
                    let literal = self.literal(&name.replace('/', "."));
                    self.call(
                        "java/lang/String",
                        "equals",
                        "(Ljava/lang/Object;)Z",
                        [literal, get(key)],
                    )?;
                    let id = self.l.classes.load(name)?;
                    self.c
                        .extend([If(EMPTY), Call(self.l.class_mirror(id).1), Return, End]);
                }
                self.fail("java/io/InvalidClassException", "Unsupported argument")?;
            }
            "checkInput" => {
                let (sink, out) = self.record()?;
                for name in ["depth", "references", "arrayLength", "streamBytes"] {
                    self.call(
                        "java/io/ObjectInputFilter$FilterInfo",
                        name,
                        "()J",
                        [get(out), get(1)],
                    )?;
                    self.invoke(DATA_OUT, "writeLong", "(J)V")?;
                }
                let data = self.bytes(sink)?;
                let bytes = self.l.classes.load("[B")?;
                self.read("handle")?;
                self.c.extend([
                    I32Const(event::FILTER),
                    get(data),
                    cast(bytes),
                    I32Const(0),
                    self.l.new_array(bytes),
                    Call(self.l.import(Import::RemoteRmi)),
                    I64Const(1),
                    I64Eq,
                    If(BlockType::Result(PAYLOAD)),
                ]);
                let status = Builtin::Serialization(
                    super::super::super::resource::serialization::Class::FilterStatus,
                );
                let ok = self.l.object_constant(status, "UNDECIDED").index;
                let denied = self.l.object_constant(status, "REJECTED").index;
                self.c.extend([GlobalGet(ok), Else, GlobalGet(denied), End]);
            }
            _ => bail!("unknown RMI stream hook"),
        }
        Ok(())
    }
    pub(super) fn exchange(&mut self, peer: u32, fresh: u32) -> Result<u32> {
        let keep = self.int();
        let source = self.object();
        let sink = self.object();
        self.call(
            SOCKET,
            "getInputStream",
            "()Ljava/io/InputStream;",
            [get(peer)],
        )?;
        self.c.push(LocalSet(source));
        self.call(
            SOCKET,
            "getOutputStream",
            "()Ljava/io/OutputStream;",
            [get(peer)],
        )?;
        self.c.push(LocalSet(sink));
        let input = self.new(DATA_IN, IN_CTOR, [get(source)])?;
        let output = self.new(DATA_OUT, OUT_CTOR, [get(sink)])?;
        self.c
            .extend([I32Const(1), LocalSet(keep), get(fresh), If(EMPTY)]);
        self.call(SOCKET, "setSoTimeout", "(I)V", [get(peer), I32Const(5000)])?;
        let header = self.array("[B", 7)?;
        self.call(DATA_IN, "readFully", "([B)V", [get(input), get(header)])?;
        let (bytes, record) = self.record()?;
        self.call(DATA_OUT, "write", "([B)V", [get(record), get(header)])?;
        self.call(
            SOCKET,
            "getInetAddress",
            "()Ljava/net/InetAddress;",
            [get(record), get(peer)],
        )?;
        self.invoke(ADDRESS, "getHostAddress", "()Ljava/lang/String;")?;
        self.invoke(DATA_OUT, "writeUTF", "(Ljava/lang/String;)V")?;
        self.call(SOCKET, "getPort", "()I", [get(record), get(peer)])?;
        self.invoke(DATA_OUT, "writeInt", "(I)V")?;
        let data = self.bytes(bytes)?;
        let answer = self.step(event::HANDSHAKE, Some(data))?;
        self.c
            .extend([get(answer), I32Const(0), I32LtS, LocalTee(keep), If(EMPTY)]);
        self.packet(output, answer)?;
        self.call(DATA_OUT, "flush", "()V", [get(output)])?;
        self.call(DATA_IN, "readUTF", "()Ljava/lang/String;", [get(input)])?;
        self.c.push(Drop);
        self.call(DATA_IN, "readInt", "()I", [get(input)])?;
        self.c.extend([Drop, End, Else]);
        self.call(SOCKET, "setSoTimeout", "(I)V", [get(peer), I32Const(2)])?;
        self.c.push(End);
        let op = self.int();
        self.c.push(Block(EMPTY));
        self.begin_try();
        self.call(DATA_IN, "readByte", "()B", [get(input)])?;
        self.c.push(LocalSet(op));
        self.catch("java/net/SocketTimeoutException")?;
        self.c
            .extend([get(fresh), I32Eqz, LocalSet(keep), Br(1), End]);
        self.call(SOCKET, "setSoTimeout", "(I)V", [get(peer), I32Const(5000)])?;
        let data = self.single_byte(get(op))?;
        let action = self.step(event::OPERATION, Some(data))?;
        self.c.extend([get(action), I32Const(0), I32LtS, If(EMPTY)]);
        self.packet(output, action)?;
        self.c.extend([
            Else,
            get(action),
            I32Const(Action::Ack as i32),
            I32Eq,
            If(EMPTY),
            get(input),
        ]);
        self.static_call(
            "java/rmi/server/UID",
            "read",
            "(Ljava/io/DataInput;)Ljava/rmi/server/UID;",
        )?;
        self.c.extend([Drop, Else]);
        self.dispatch(input, output)?;
        self.c.extend([End, End]);
        self.call(DATA_OUT, "flush", "()V", [get(output)])?;
        self.c.push(End);
        Ok(keep)
    }
    pub(super) fn packet(&mut self, out: u32, negative_len: u32) -> Result<()> {
        self.c.push(get(out));
        self.read("reply")?;
        self.c
            .extend([I32Const(0), I32Const(0), get(negative_len), I32Sub]);
        self.invoke(DATA_OUT, "write", "([BII)V")
    }
}
