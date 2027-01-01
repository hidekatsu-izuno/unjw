//! JVM instruction assembly in the guest. Slot counts use JVM
//! words, so category-2 operands and local variables occupy two words.
use super::*;
mod branches;
mod joins;
pub(super) mod type_annotations;
mod blocks;
mod handlers;
mod lines;
mod scopes;
pub(in crate::wasm::bytecode::class_file) use scopes::Scope;
mod members;
pub(in crate::wasm::bytecode::class_file) use members::Member;
mod switches;
mod typed;
mod operands;
use crate::wasm::bytecode::opcodes;
pub(in crate::wasm::bytecode::class_file) use handlers::Catch;
pub(in crate::wasm::bytecode::class_file) use typed::Typed;
const TK: Builtin = Builtin::Opcodes(opcodes::Class::TypeKind);
const BUF: u32 = 1;
const DEPTH: u32 = 2;
const MAX_STACK: u32 = 3;
const MAX_LOCALS: u32 = 4;
const NEXT: u32 = 5;
const PARAMS: u32 = 6;
const STATIC_METHOD: u32 = 7;
const TERMINATED: u32 = 8;
const START: u32 = 9;
const END_LABEL: u32 = 10;
const LAST: u32 = 11;
const PATCHES: u32 = 12;
const FRAMES: u32 = 13;
const FRAME_COUNT: u32 = 14;
const STACK_TAG: u32 = 15;
const INITIAL: u32 = 16;
const EXTRA: u32 = 17;
const SIGNATURE: u32 = 35;
const CLASS_BUILDER: u32 = 37;
const RESOLVER: u32 = 38;
const FIRST_HANDLER: u32 = 18;
const LAST_HANDLER: u32 = 19;
const HANDLERS: u32 = 20;
const HANDLER_COUNT: u32 = 21;
const PENDING: u32 = 22;
const LINES: u32 = 23;
const LINE_PC: u32 = 24;
const LINE_NO: u32 = 25;
const WRITTEN_LINE: u32 = 26;
pub(in crate::wasm::bytecode::class_file) const FIELDS: [ValType; 39] = [
    PAYLOAD, PAYLOAD, INT, INT, INT, INT, PAYLOAD, INT, INT, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD,
    PAYLOAD, INT, INT, INT, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, INT, INT, PAYLOAD, INT, INT, INT,
    PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, INT, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD,
    PAYLOAD, PAYLOAD,
];
#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    TagDesc, JoinTag, CommonType, JoinLocals,
    MapLabel,
    BlockLocal,
    Structured(u8,bool),
    Catching(u8),
    Forward(&'static str,&'static str),
    Build,
    Catch(Catch),
    Finish,
    Resume,
    Start,
    End,
    New,
    Bound,
    Bind,
    Jump(i32),
    LookupSwitch,
    Typed(Typed),
    Member(Member),
    Line,
    Scope(Scope, bool),
    TableSwitch(bool),
    Branch,
    Mapper,
    Name,
    Receiver,
    Parameter,
    Allocate,
    Reference(i32, Form),
    Fixed(i32),
    Load(Load),
    Operand(i32),
    With,
}

pub(super) fn reject<R: Read + Seek>(error: Builtin, l: &mut Linker<R>, c: &mut Code) {
    c.push(If(E));
    throw(error, l, c);
    c.push(End);
}

fn build<R: Read + Seek>(method: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    // Locals 2 descriptor, 3 parameter slots, 4 arity, 5 cursor,
    // 6 next local, 7 static bit, 8 builder.
    nonnull(1, l, c);
    let b = l.builtin_instance(DirectCodeBuilder.builtin());
    let buf = l.builtin_instance(Buffer.builtin());
    let attr = l.builtin_instance(GeneratedCode.builtin());
    let slots = l.classes.load("[I")?;
    let bytes = l.classes.load("[B")?;
    let desc = MethodTypeDesc.builtin();
    field(method, 2, 0, c);
    c.extend([
        call(Utf8Entry.builtin(), "stringValue", TEXT, l)?,
        Call(static_call(
            method,
            desc,
            "ofDescriptor",
            "(Ljava/lang/String;)Ljava/lang/constant/MethodTypeDesc;",
            l,
        )?),
        LocalTee(2),
        call(desc, "parameterCount", "()I", l)?,
        LocalTee(4),
        ArrayNewDefault(slots),
        LocalSet(3),
    ]);
    field(method, 3, 0, c);
    c.extend([
        I32Const(STATIC as i32),
        I32And,
        LocalTee(7),
        I32Eqz,
        LocalSet(6),
    ]);
    code::start(5, 4, c);
    c.extend([
        LocalGet(3),
        cast(slots),
        LocalGet(5),
        LocalGet(6),
        ArraySet(slots),
        LocalGet(6),
        LocalGet(2),
        LocalGet(5),
        call(
            desc,
            "parameterType",
            "(I)Ljava/lang/constant/ClassDesc;",
            l,
        )?,
        Call(static_call(
            method,
            TK,
            "from",
            "(Ljava/lang/invoke/TypeDescriptor$OfField;)Ljava/lang/classfile/TypeKind;",
            l,
        )?),
        call(TK, "slotSize", "()I", l)?,
        I32Add,
        LocalSet(6),
    ]);
    code::end(5, c);
    field(method, 0, 0, c);
    field(method, 0, 0, c);
    c.extend([
        I32Const(64),
        ArrayNewDefault(bytes),
        I32Const(0),
        StructNew(buf),
        I32Const(0),
        I32Const(0),
        LocalGet(6),
        LocalGet(6),
        LocalGet(3),
        LocalGet(7),
        I32Const(0),
        RefNull(NULL_REF),
        RefNull(NULL_REF),
        RefNull(NULL_REF),
        RefNull(NULL_REF),
        RefNull(NULL_REF),
        I32Const(0),
        I32Const(0),
        LocalGet(6),
        RefNull(NULL_REF),
        RefNull(NULL_REF),
        RefNull(NULL_REF),
        RefNull(NULL_REF),
        I32Const(0),
        I32Const(0),
        RefNull(NULL_REF),
        I32Const(-1),
        I32Const(0),
        I32Const(-1),
        RefNull(NULL_REF),
        RefNull(NULL_REF),
        RefNull(NULL_REF),
        RefNull(NULL_REF),
        I32Const(0),
        RefNull(NULL_REF),
        RefNull(NULL_REF),
        RefNull(NULL_REF),
        LocalGet(2),
        RefNull(NULL_REF),
    ]);
    field(method, 5, 0, c);
    c.extend([
        RefNull(NULL_REF),
        StructNew(b),
        LocalSet(8),
    ]);
    branches::initialize(b, l, c);
    c.extend([
        LocalGet(1),
        LocalGet(8),
        call(
            Builtin::Sam(sam::CONSUMER),
            "accept",
            "(Ljava/lang/Object;)V",
            l,
        )?,
    ]);

    c.extend([
        LocalGet(0),
        LocalGet(8),
        StructNew(attr),
        call(ClassFileBuilder.builtin(), "with", WITH, l)?,
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, INT, INT, INT, INT, PAYLOAD])
}

// The attribute name has already been emitted.
pub(super) fn write<R: Read + Seek>(
    tail: u32,
    builder: u32,
    item: u32,
    tmp: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let b = l.builtin_instance(DirectCodeBuilder.builtin());
    let buf = l.builtin_instance(Buffer.builtin());
    let w = Buffer.builtin();
    c.extend([
        LocalGet(item),
        LocalGet(builder),
        call(
            GeneratedCode.builtin(),
            "$finish",
            "(Ljava/lang/classfile/ClassBuilder;)V",
            l,
        )?,
    ]);
    field(l.builtin_instance(GeneratedCode.builtin()), 0, item, c);
    c.push(LocalSet(tmp));
    field(b, TERMINATED, tmp, c);
    c.push(I32Eqz);
    reject(Builtin::IllegalArgumentException, l, c);
    field(b, BUF, tmp, c);
    c.extend([call(w, "size", "()I", l)?, I32Const(65535), I32GtU]);
    reject(Builtin::IllegalArgumentException, l, c);
    c.push(LocalGet(tail));
    field(b, BUF, tmp, c);
    c.extend([call(w, "size", "()I", l)?, I32Const(12), I32Add]);
    field(b, HANDLER_COUNT, tmp, c);
    c.extend([I32Const(8), I32Mul, I32Add]);
    scopes::size(b, tmp, l, c)?;
    lines::size(b, tmp, l, c)?;
    branches::frame_size(b, tmp, l, c)?;
    c.extend([call(w, "writeInt", "(I)V", l)?]);
    for slot in [MAX_STACK, MAX_LOCALS] {
        c.push(LocalGet(tail));
        field(b, slot, tmp, c);
        c.push(call(w, "writeU2", "(I)V", l)?);
    }
    field(b, BUF, tmp, c);
    c.push(LocalSet(tmp));
    c.push(LocalGet(tail));
    field(buf, writer::SIZE, tmp, c);
    c.extend([call(w, "writeInt", "(I)V", l)?, LocalGet(tail)]);
    field(buf, writer::BYTES, tmp, c);
    c.push(I32Const(0));
    field(buf, writer::SIZE, tmp, c);
    c.push(call(w, "writeBytes", "([BII)V", l)?);
    field(l.builtin_instance(GeneratedCode.builtin()), 0, item, c);
    c.push(LocalSet(tmp));
    handlers::write(b, tmp, tail, l, c)?;
    field(l.builtin_instance(GeneratedCode.builtin()), 0, item, c);
    c.push(LocalSet(tmp));
    c.push(LocalGet(tail));
    field(b, scopes::COUNT, tmp, c);
    lines::enabled(b, tmp, c);
    c.push(I32Add);
    branches::enabled(b, tmp, c);
    c.extend([I32Add, call(w, "writeU2", "(I)V", l)?]);
    scopes::write(b, tmp, tail, l, c)?;
    lines::write(b, tmp, tail, l, c)?;
    branches::write_frames(b, tmp, tail, l, c)?;
    Ok(())
}

fn effect(op: i32) -> Option<(i32, i32)> {
    Some(match op {
        0 | 177 => (0, 0),
        1..=8 | 11..=13 => (0, 1),
        9 | 10 | 14 | 15 => (0, 2),
        47 | 49 => (2, 2),
        46..=53 => (2, 1),
        80 | 82 => (4, 0),
        79..=86 => (3, 0),
        87 | 172 | 174 | 176 | 191 | 194 | 195 => (1, 0),
        88 | 173 | 175 => (2, 0),
        89..=91 => (op - 88, op - 87),
        92..=94 => (op - 90, op - 88),
        95 => (2, 2),
        96..=115 | 126..=131 => {
            if op % 2 == 0 {
                (2, 1)
            } else {
                (4, 2)
            }
        }
        116 | 118 | 134 | 139 | 145..=147 | 190 => (1, 1),
        117 | 119 | 138 | 143 => (2, 2),
        120 | 122 | 124 => (2, 1),
        121 | 123 | 125 => (3, 2),
        133 | 135 | 140 | 141 => (1, 2),
        136 | 137 | 142 | 144 => (2, 1),
        148 | 151 | 152 => (4, 1),
        149 | 150 => (2, 1),
        _ => return None,
    })
}

fn stack<R: Read + Seek>(
    b: u32,
    pop: i32,
    push: i32,
    terminal: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) {
    adjust(b, I32Const(pop), I32Const(push), terminal, l, c);
}

fn adjust<R: Read + Seek>(
    b: u32,
    pop: W<'static>,
    push: W<'static>,
    terminal: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) {
    let growing = !matches!((&pop,&push),(I32Const(a),I32Const(b)) if a>=b);
    field(b, TERMINATED, 0, c);
    c.extend([
        If(E),
        LocalGet(0),
        call(DirectCodeBuilder.builtin(), "$resume", "()V", l).expect("CodeBuilder resume"),
        End,
    ]);
    field(b, DEPTH, 0, c);
    c.extend([pop.clone(), I32LtS]);
    reject(Builtin::IllegalArgumentException, l, c);
    c.extend([LocalGet(0), cast(b)]);
    field(b, DEPTH, 0, c);
    c.extend([pop, I32Sub, push, I32Add, put(b, DEPTH)]);
    // A join with a nonempty stack needs a verification type, not just depth.
    c.extend([LocalGet(0), cast(b), I32Const(0), put(b, STACK_TAG)]);
    if growing {
        field(b, DEPTH, 0, c);
        c.extend([I32Const(65535), I32GtU]);
        reject(Builtin::IllegalArgumentException, l, c);
        field(b, DEPTH, 0, c);
        field(b, MAX_STACK, 0, c);
        c.extend([I32GtU, If(E), LocalGet(0), cast(b)]);
        field(b, DEPTH, 0, c);
        c.extend([put(b, MAX_STACK), End]);
    }
    if terminal {
        c.extend([LocalGet(0), cast(b), I32Const(1), put(b, TERMINATED)]);
    }
}

fn byte<R: Read + Seek>(b: u32, value: W<'static>, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    field(b, BUF, 0, c);
    c.extend([value, call(Buffer.builtin(), "writeU1", "(I)V", l)?]);
    Ok(())
}

fn operand<R: Read + Seek>(b: u32, op: i32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let w = Buffer.builtin();
    let u1 = call(w, "writeU1", "(I)V", l)?;
    let u2 = call(w, "writeU2", "(I)V", l)?;
    if op == 16 || op == 17 {
        c.extend([
            LocalGet(1),
            LocalGet(1),
            if op == 16 { I32Extend8S } else { I32Extend16S },
            I32Ne,
        ]);
        reject(Builtin::IllegalArgumentException, l, c);
        stack(b, 0, 1, false, l, c);
        branches::set_tag(b, 1, c);
        byte(b, I32Const(op), l, c)?;
        field(b, BUF, 0, c);
        c.extend([LocalGet(1), if op == 16 { u1 } else { u2 }]);
        return Ok(());
    }
    let inc = op == 132;
    let width = if matches!(op, 22 | 24 | 55 | 57) {
        2
    } else {
        1
    };
    c.extend([LocalGet(1), I32Const(65535 - width), I32GtU]);
    reject(Builtin::IllegalArgumentException, l, c);
    if inc {
        c.extend([LocalGet(2), LocalGet(2), I32Extend16S, I32Ne]);
        reject(Builtin::IllegalArgumentException, l, c);
    }
    if op == 58 {
        // Save the incoming verification type across the stack adjustment.
        c.extend([LocalGet(0), cast(b)]);
        field(b, STACK_TAG, 0, c);
    }
    stack(
        b,
        if op >= 54 && !inc { width } else { 0 },
        if op < 54 { width } else { 0 },
        false,
        l,
        c,
    );
    c.extend([LocalGet(1), I32Const(width), I32Add]);
    field(b, MAX_LOCALS, 0, c);
    c.extend([
        I32GtU,
        If(E),
        LocalGet(0),
        cast(b),
        LocalGet(1),
        I32Const(width),
        I32Add,
        put(b, MAX_LOCALS),
        End,
    ]);
    if op == 58 {
        c.push(put(b, STACK_TAG));
    }
    branches::local(b, op, l, c)?;
    if op == 58 {
        branches::set_tag(b, 0, c);
    }
    if !inc {
        let base = if op < 54 {
            26 + (op - 21) * 4
        } else {
            59 + (op - 54) * 4
        };
        c.extend([LocalGet(1), I32Const(4), I32LtU, If(E)]);
        field(b, BUF, 0, c);
        c.extend([
            LocalGet(1),
            I32Const(base),
            I32Add,
            u1.clone(),
            LocalGet(0),
            Return,
            End,
        ]);
    }
    c.extend([LocalGet(1), I32Const(255), I32GtU]);
    if inc {
        c.extend([LocalGet(2), LocalGet(2), I32Extend8S, I32Ne, I32Or]);
    }
    c.push(If(E));
    byte(b, I32Const(196), l, c)?;
    for (wide, write) in [(true, u2), (false, u1)] {
        byte(b, I32Const(op), l, c)?;
        for slot in 1..=if inc { 2 } else { 1 } {
            field(b, BUF, 0, c);
            c.extend([LocalGet(slot), write.clone()]);
        }
        if wide {
            c.push(Else);
        }
    }
    c.push(End);
    Ok(())
}

impl Op {
    pub(in crate::wasm::bytecode::class_file) fn emit<R: Read + Seek>(
        self,
        id: u32,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<Vec<ValType>> {
        let b = l.builtin_instance(DirectCodeBuilder.builtin());
        match self {
            Self::Structured(mode,explicit) => return blocks::structured(mode,explicit,b,l,c),
            Self::BlockLocal => return blocks::allocate(id,l,c),
            Self::Forward(name,desc) => return blocks::forward(id,name,desc,l,c),
            Self::Catching(mode) => return blocks::catching(mode,id,b,l,c),
            Self::TagDesc => return joins::descriptor(b,l,c),
            Self::JoinTag => return joins::tag(b,l,c),
            Self::CommonType => return joins::common(b,l,c),
            Self::JoinLocals => return joins::locals(l,c),
            Self::MapLabel => return branches::map_label(b, l, c),
            Self::Build => return build(id, l, c),
            Self::Scope(scope, symbol) => return scope.emit(id, b, symbol, l, c),
            Self::Line => return lines::emit(b, l, c),
            Self::Member(op) => return op.emit(l, c),
            Self::Typed(op) => return op.emit(b, l, c),
            Self::Catch(mode) => return handlers::emit(b, mode, l, c),
            Self::Resume => return handlers::resume(b, l, c),
            Self::Finish => {
                field(id, 0, 0, c);
                c.push(LocalSet(8));
                field(b, PENDING, 8, c);
                reject(Builtin::UnsupportedOperationException, l, c);
                // Local 9 controls frame generation. Local 10 keeps the flags
                // across handler processing, which reuses parameter 1.
                let builder = l.builtin_instance(DirectBuilder.builtin());
                field(builder, 10, 1, c);
                c.push(LocalSet(14));
                field(builder, 9, 1, c);
                c.extend([
                    LocalTee(10),
                    I32Const(options::GENERATE_STACK_MAPS),
                    I32And,
                    I32Eqz,
                    I32Eqz,
                ]);
                field(builder, 1, 1, c);
                c.extend([
                    I32Const(50),
                    I32GeU,
                    I32Or,
                    LocalGet(10),
                    I32Const(options::DROP_STACK_MAPS),
                    I32And,
                    I32Eqz,
                    I32And,
                    LocalSet(9),
                ]);

                branches::finish(b, l, c)?;
                return Ok(vec![
                    PAYLOAD, PAYLOAD, INT, INT, INT, INT, PAYLOAD, INT, INT, INT, INT, PAYLOAD,
                    PAYLOAD, INT, PAYLOAD, INT, PAYLOAD, INT, INT, PAYLOAD, INT, INT,
                ]);
            }
            Self::LookupSwitch | Self::TableSwitch(_) => return switches::emit(self, id, b, l, c),
            Self::Start
            | Self::End
            | Self::New
            | Self::Bound
            | Self::Bind
            | Self::Jump(_)
            | Self::Branch => return branches::emit(self, b, l, c),
            Self::Reference(op, form) => return reference(id, b, op, form, l, c),
            Self::Load(kind) => return kind.emit(b, l, c),
            Self::Mapper => c.push(Call(static_call(
                id,
                Attributes.builtin(),
                "code",
                MAPPER,
                l,
            )?)),
            Self::Name => {
                c.push(Call(word("Code", l)));
                c.extend(unbound_utf8(l));
            }
            Self::Receiver => {
                field(b, STATIC_METHOD, 0, c);
                reject(Builtin::IllegalStateException, l, c);
                c.push(I32Const(0));
            }
            Self::Parameter => {
                let slots = l.classes.load("[I")?;
                c.extend([LocalGet(1), I32Eqz, If(E)]);
                field(b, STATIC_METHOD, 0, c);
                c.extend([I32Eqz, Return, End, LocalGet(1)]);
                field(b, PARAMS, 0, c);
                c.extend([cast(slots), ArrayLen, I32GeU]);
                reject(Builtin::ArrayIndexOutOfBoundsException, l, c);
                field(b, PARAMS, 0, c);
                c.extend([cast(slots), LocalGet(1), ArrayGet(slots)]);
            }
            Self::Allocate => {
                nonnull(1, l, c);
                field(b, NEXT, 0, c);
                c.extend([LocalGet(0), cast(b)]);
                field(b, NEXT, 0, c);
                c.extend([
                    LocalGet(1),
                    call(TK, "slotSize", "()I", l)?,
                    I32Add,
                    put(b, NEXT),
                ]);
            }
            Self::Fixed(op) => {
                let (pop, push) = effect(op).expect("fixed opcode");
                stack(b, pop, push, matches!(op, 172..=177 | 191), l, c);
                branches::fixed_tag(b, op, c);
                byte(b, I32Const(op), l, c)?;
                c.push(LocalGet(0));
            }
            Self::Operand(op) => {
                operand(b, op, l, c)?;
                c.push(LocalGet(0));
            }
            Self::With => {
                nonnull(1, l, c);
                switches::with(l, c)?;
                typed::with(l, c)?;
                operands::with(l, c)?;
                lines::with(l, c)?;
                scopes::with(id, b, l, c)?;
                type_annotations::with(b, l, c);
                members::with(l, c)?;
                branches::with(l, c)?;
                let instruction = Builtin::by_name("java/lang/classfile/Instruction").unwrap();
                let ty = l.classes.load_builtin(instruction);
                c.push(LocalGet(1));
                l.type_test(ty, c);
                c.push(I32Eqz);
                reject(Builtin::UnsupportedOperationException, l, c);
                c.extend([
                    LocalGet(1),
                    call(instruction, "opcode", "()Ljava/lang/classfile/Opcode;", l)?,
                    call(
                        Builtin::Opcodes(opcodes::Class::Opcode),
                        "bytecode",
                        "()I",
                        l,
                    )?,
                    LocalSet(2),
                    Block(E),
                ]);
                let mut groups = std::collections::BTreeMap::new();
                for op in 0..=195 {
                    if let Some((pop, push)) = effect(op) {
                        groups
                            .entry((pop, push, matches!(op, 172..=177 | 191)))
                            .or_insert_with(Vec::new)
                            .push(op);
                    }
                }
                for ((pop, push, terminal), ops) in groups {
                    for (i, op) in ops.into_iter().enumerate() {
                        c.extend([LocalGet(2), I32Const(op), I32Eq]);
                        if i != 0 {
                            c.push(I32Or);
                        }
                    }
                    c.push(If(E));
                    stack(b, pop, push, terminal, l, c);
                    c.extend([Br(1), End]);
                }
                throw(Builtin::UnsupportedOperationException, l, c);
                c.push(End);
                byte(b, LocalGet(2), l, c)?;
                c.push(LocalGet(0));
                return Ok(vec![INT]);
            }
        }
        Ok(vec![])
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Load {
    Int,
    Long,
    Float,
    Double,
    Object,
    Desc,
    Entry,
}
const LDC: &str =
    "(Ljava/lang/classfile/constantpool/LoadableConstantEntry;)Ljava/lang/classfile/CodeBuilder;";
const LOADABLE: &str =
    "(Ljava/lang/constant/ConstantDesc;)Ljava/lang/classfile/constantpool/LoadableConstantEntry;";
impl Load {
    fn emit<R: Read + Seek>(self, b: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
        use crate::wasm::bytecode::boxing::Primitive;
        let cb = CodeBuilder.builtin();
        let entry = LoadableConstantEntry.builtin();
        if matches!(self, Self::Entry) {
            nonnull(1, l, c);
            field(b, 0, 0, c);
            c.extend([
                LocalGet(1),
                call(
                    PoolEntry.builtin(),
                    "constantPool",
                    "()Ljava/lang/classfile/constantpool/ConstantPool;",
                    l,
                )?,
                call(
                    CPB,
                    "canWriteDirect",
                    "(Ljava/lang/classfile/constantpool/ConstantPool;)Z",
                    l,
                )?,
                I32Eqz,
                If(E),
            ]);
            field(b, 0, 0, c);
            c.extend([
                LocalGet(1),
                call(
                    entry,
                    "constantValue",
                    "()Ljava/lang/constant/ConstantDesc;",
                    l,
                )?,
                call(CPB, "loadableConstantEntry", LOADABLE, l)?,
                LocalSet(1),
                End,
                LocalGet(1),
                call(PoolEntry.builtin(), "index", "()I", l)?,
                LocalSet(2),
                LocalGet(1),
                call(entry, "typeKind", "()Ljava/lang/classfile/TypeKind;", l)?,
                call(TK, "slotSize", "()I", l)?,
                I32Const(2),
                I32Eq,
                If(E),
            ]);
            stack(b, 0, 2, false, l, c);
            branches::constant_tag(b, 2, l, c)?;
            byte(b, I32Const(20), l, c)?;
            c.push(Else);
            stack(b, 0, 1, false, l, c);
            branches::constant_tag(b, 1, l, c)?;
            c.extend([LocalGet(2), I32Const(256), I32LtU, If(E)]);
            byte(b, I32Const(18), l, c)?;
            byte(b, LocalGet(2), l, c)?;
            c.extend([LocalGet(0), Return, End]);
            byte(b, I32Const(19), l, c)?;
            c.push(End);
            field(b, BUF, 0, c);
            c.extend([
                LocalGet(2),
                call(Buffer.builtin(), "writeU2", "(I)V", l)?,
                LocalGet(0),
            ]);
            return Ok(vec![INT]);
        }
        if matches!(self, Self::Object) {
            let descs = ConstantDescs.builtin();
            let ty = l.classes.load_builtin(descs);
            c.extend([
                Call(l.initialize(ty)),
                LocalGet(1),
                RefIsNull,
                LocalGet(1),
                GlobalGet(l.object_constant(descs, "NULL").index),
                RefEq,
                I32Or,
                If(E),
                LocalGet(0),
                call(cb, "aconst_null", "()Ljava/lang/classfile/CodeBuilder;", l)?,
                Return,
                End,
            ]);
            for (p, name, ty, desc) in [
                (
                    Primitive::Int,
                    "intValue",
                    "()I",
                    "(I)Ljava/lang/classfile/CodeBuilder;",
                ),
                (
                    Primitive::Long,
                    "longValue",
                    "()J",
                    "(J)Ljava/lang/classfile/CodeBuilder;",
                ),
                (
                    Primitive::Float,
                    "floatValue",
                    "()F",
                    "(F)Ljava/lang/classfile/CodeBuilder;",
                ),
                (
                    Primitive::Double,
                    "doubleValue",
                    "()D",
                    "(D)Ljava/lang/classfile/CodeBuilder;",
                ),
            ] {
                let wrapper = Builtin::Wrapper(p);
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(wrapper))),
                    If(E),
                    LocalGet(0),
                    LocalGet(1),
                    call(wrapper, name, ty, l)?,
                    call(cb, "loadConstant", desc, l)?,
                    Return,
                    End,
                ]);
            }
        }
        let (factory, desc) = match self {
            Self::Int => {
                c.extend([LocalGet(1), I32Const(1), I32Add, I32Const(7), I32LtU, If(E)]);
                stack(b, 0, 1, false, l, c);
                branches::set_tag(b, 1, c);
                field(b, BUF, 0, c);
                c.extend([
                    LocalGet(1),
                    I32Const(3),
                    I32Add,
                    call(Buffer.builtin(), "writeU1", "(I)V", l)?,
                    LocalGet(0),
                    Return,
                    End,
                ]);
                for (name, test) in [("bipush", I32Extend8S), ("sipush", I32Extend16S)] {
                    c.extend([
                        LocalGet(1),
                        LocalGet(1),
                        test,
                        I32Eq,
                        If(E),
                        LocalGet(0),
                        LocalGet(1),
                        call(cb, name, "(I)Ljava/lang/classfile/CodeBuilder;", l)?,
                        Return,
                        End,
                    ]);
                }
                (
                    "intEntry",
                    "(I)Ljava/lang/classfile/constantpool/IntegerEntry;",
                )
            }
            Self::Long | Self::Float | Self::Double => {
                for n in 0..=if matches!(self, Self::Float) { 2 } else { 1 } {
                    c.push(LocalGet(1));
                    let (op, width) = match self {
                        Self::Long => {
                            c.extend([I64Const(n as i64), I64Eq]);
                            (9 + n, 2)
                        }
                        Self::Float => {
                            c.extend([
                                I32ReinterpretF32,
                                I32Const((n as f32).to_bits() as i32),
                                I32Eq,
                            ]);
                            (11 + n, 1)
                        }
                        _ => {
                            c.extend([
                                I64ReinterpretF64,
                                I64Const((n as f64).to_bits() as i64),
                                I64Eq,
                            ]);
                            (14 + n, 2)
                        }
                    };
                    c.push(If(E));
                    stack(b, 0, width, false, l, c);
                    branches::fixed_tag(b, op, c);
                    byte(b, I32Const(op), l, c)?;
                    c.extend([LocalGet(0), Return, End]);
                }
                match self {
                    Self::Long => (
                        "longEntry",
                        "(J)Ljava/lang/classfile/constantpool/LongEntry;",
                    ),
                    Self::Float => (
                        "floatEntry",
                        "(F)Ljava/lang/classfile/constantpool/FloatEntry;",
                    ),
                    _ => (
                        "doubleEntry",
                        "(D)Ljava/lang/classfile/constantpool/DoubleEntry;",
                    ),
                }
            }
            Self::Object | Self::Desc => {
                nonnull(1, l, c);
                ("loadableConstantEntry", LOADABLE)
            }
            Self::Entry => unreachable!(),
        };
        c.push(LocalGet(0));
        field(b, 0, 0, c);
        c.extend([
            LocalGet(1),
            call(CPB, factory, desc, l)?,
            call(cb, "ldc", LDC, l)?,
        ]);
        Ok(vec![])
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Form {
    Entry,
    Interface,
    Symbol,
    Select,
}

// Resolve symbols against the receiver's pool, then dispatch the entry
// overload on that same builder so chained transforms see the instruction.
pub(super) fn symbolic_reference<R: Read + Seek>(
    op: i32,
    form: Form,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    if op < 186 {
        nonnull(2, l, c);
        nonnull(3, l, c);
    }
    for iface in [true, false] {
        if matches!(form, Form::Select) {
            if iface {
                c.extend([LocalGet(4), If(E)]);
            } else {
                c.push(Else);
            }
        } else if iface != (op == 185) {
            continue;
        }
        let (name, factory, desc, entry) = match op {
            178..=181 => (
                ["getstatic", "putstatic", "getfield", "putfield"][(op - 178) as usize],
                "fieldRefEntry",
                "(Ljava/lang/constant/ClassDesc;Ljava/lang/String;Ljava/lang/constant/ClassDesc;)Ljava/lang/classfile/constantpool/FieldRefEntry;",
                "(Ljava/lang/classfile/constantpool/FieldRefEntry;)Ljava/lang/classfile/CodeBuilder;",
            ),
            182..=185 => {
                let name = [
                    "invokevirtual",
                    "invokespecial",
                    "invokestatic",
                    "invokeinterface",
                ][(op - 182) as usize];
                if iface {
                    (
                        name,
                        "interfaceMethodRefEntry",
                        "(Ljava/lang/constant/ClassDesc;Ljava/lang/String;Ljava/lang/constant/MethodTypeDesc;)Ljava/lang/classfile/constantpool/InterfaceMethodRefEntry;",
                        "(Ljava/lang/classfile/constantpool/InterfaceMethodRefEntry;)Ljava/lang/classfile/CodeBuilder;",
                    )
                } else {
                    (
                        name,
                        "methodRefEntry",
                        "(Ljava/lang/constant/ClassDesc;Ljava/lang/String;Ljava/lang/constant/MethodTypeDesc;)Ljava/lang/classfile/constantpool/MethodRefEntry;",
                        "(Ljava/lang/classfile/constantpool/MethodRefEntry;)Ljava/lang/classfile/CodeBuilder;",
                    )
                }
            }
            186 => (
                "invokedynamic",
                "invokeDynamicEntry",
                "(Ljava/lang/constant/DynamicCallSiteDesc;)Ljava/lang/classfile/constantpool/InvokeDynamicEntry;",
                "(Ljava/lang/classfile/constantpool/InvokeDynamicEntry;)Ljava/lang/classfile/CodeBuilder;",
            ),
            _ => (
                match op {
                    187 => "new_",
                    189 => "anewarray",
                    192 => "checkcast",
                    193 => "instanceOf",
                    _ => unreachable!(),
                },
                "classEntry",
                CLASS_DESC,
                "(Ljava/lang/classfile/constantpool/ClassEntry;)Ljava/lang/classfile/CodeBuilder;",
            ),
        };
        c.push(LocalGet(0));
        c.extend([
            LocalGet(0),
            call(ClassFileBuilder.builtin(), "constantPool",
                "()Ljava/lang/classfile/constantpool/ConstantPoolBuilder;", l)?,
        ]);
        c.push(LocalGet(1));
        if op < 186 {
            c.extend([LocalGet(2), LocalGet(3)]);
        }
        c.extend([
            call(CPB, factory, desc, l)?,
            call(CodeBuilder.builtin(), name, entry, l)?,
            Return,
        ]);
    }
    if matches!(form, Form::Select) {
        c.extend([End, Unreachable]);
    }
    Ok(())
}

fn reference<R: Read + Seek>(
    id: u32,
    b: u32,
    op: i32,
    form: Form,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    nonnull(1, l, c);
    if matches!(form, Form::Symbol | Form::Select) {
        symbolic_reference(op, form, l, c)?;
        return Ok(vec![]);
    }
    // 2 method descriptor, 3 arity, 4 iterator, 5 consumed, 6 produced.
    let kind = Call(static_call(
        id,
        TK,
        "from",
        "(Ljava/lang/invoke/TypeDescriptor$OfField;)Ljava/lang/classfile/TypeKind;",
        l,
    )?);
    let size = call(TK, "slotSize", "()I", l)?;
    match op {
        178..=181 => {
            let get = op == 178 || op == 180;
            c.extend([
                LocalGet(1),
                call(
                    Builtin::MemberEntry(M::FieldRefEntry),
                    "typeSymbol",
                    "()Ljava/lang/constant/ClassDesc;",
                    l,
                )?,
                kind,
                size,
                LocalSet(if get { 6 } else { 5 }),
            ]);
            if op >= 180 {
                c.extend([LocalGet(5), I32Const(1), I32Add, LocalSet(5)]);
            }
            adjust(b, LocalGet(5), LocalGet(6), false, l, c);
        }
        182..=186 => {
            let ty = if op == 186 {
                M::InvokeDynamicEntry
            } else if op == 185 || matches!(form, Form::Interface) {
                M::InterfaceMethodRefEntry
            } else {
                M::MethodRefEntry
            };
            let desc = MethodTypeDesc.builtin();
            c.extend([
                I32Const(i32::from(op != 184 && op != 186)),
                LocalSet(5),
                LocalGet(1),
                call(
                    Builtin::MemberEntry(ty),
                    "typeSymbol",
                    "()Ljava/lang/constant/MethodTypeDesc;",
                    l,
                )?,
                LocalTee(2),
                call(desc, "parameterCount", "()I", l)?,
                LocalSet(3),
            ]);
            code::start(4, 3, c);
            c.extend([
                LocalGet(5),
                LocalGet(2),
                LocalGet(4),
                call(
                    desc,
                    "parameterType",
                    "(I)Ljava/lang/constant/ClassDesc;",
                    l,
                )?,
                kind.clone(),
                size.clone(),
                I32Add,
                LocalSet(5),
            ]);
            code::end(4, c);
            c.extend([
                LocalGet(2),
                call(desc, "returnType", "()Ljava/lang/constant/ClassDesc;", l)?,
                kind,
                size,
                LocalSet(6),
            ]);
            adjust(b, LocalGet(5), LocalGet(6), false, l, c);
        }
        _ => stack(b, i32::from(op != 187), 1, false, l, c),
    }
    byte(b, I32Const(op), l, c)?;
    field(b, BUF, 0, c);
    c.extend([
        LocalGet(1),
        call(
            Buffer.builtin(),
            "writeIndex",
            "(Ljava/lang/classfile/constantpool/PoolEntry;)V",
            l,
        )?,
    ]);
    if op == 185 || op == 186 {
        byte(b, if op == 185 { LocalGet(5) } else { I32Const(0) }, l, c)?;
        byte(b, I32Const(0), l, c)?;
    }
    c.push(LocalGet(0));
    Ok(vec![PAYLOAD, INT, INT, INT, INT])
}
