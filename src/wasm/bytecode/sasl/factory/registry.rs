//! Per-factory registrations. Guest references stay in Wasm GC memory;
//! the host never receives a provider, listener or authentication property.
use super::*;
use crate::wasm::bytecode::collections::constructor;
use W::*;
type Code = Vec<W<'static>>;
const E: BlockType = BlockType::Empty;
const LIST: Builtin = Builtin::Collections(collections::Class::ArrayList);
// Receiver fields
const ENTRIES: u32 = 0;
const WATCHES: u32 = 1;
const SERIAL: u32 = 2;
// Entries and watches both start with the requested layer and context.
const LAYER: u32 = 0;
const APP: u32 = 1;
const DESCRIPTION: u32 = 2;
const PROVIDER: u32 = 3;
const ID: u32 = 4;
const NEXT: u32 = 5;
const LISTENER: u32 = 2;
const OBSERVED: u32 = 3;
const FOLLOWING: u32 = 4;
// Common scratch locals, after the largest method signature.
const ITEM: u32 = 6;
const PRIOR: u32 = 7;
const CHOSEN: u32 = 8;
const RESULT: u32 = 9;
const WATCH: u32 = 10;
const PREVIOUS: u32 = 11;
const PENDING: u32 = 12;
const QUERY_LAYER: u32 = 13;
const QUERY_APP: u32 = 14;
const TEMP: u32 = 15;
const BEST: u32 = 16;
const RANK: u32 = 17;
struct Table {
    factory: u32,
    registration: u32,
    watch: u32,
    equals: u32,
}
impl Table {
    fn compare(&self, ty: u32, index: u32, item: u32, arg: u32, c: &mut Code) {
        field(ty, index, item, c);
        c.extend([LocalGet(arg), Call(self.equals)]);
    }
    // Exact > app-specific > layer-specific > global. Compare registrations,
    // not providers: an explicit null suppresses less-specific defaults.
    fn select(&self, layer: u32, app: u32, c: &mut Code) {
        let t = self.registration;
        c.extend([NIL, LocalSet(CHOSEN), I32Const(-1), LocalSet(BEST)]);
        field(self.factory, ENTRIES, 0, c);
        c.extend([
            LocalSet(ITEM),
            Block(E),
            Loop(E),
            LocalGet(ITEM),
            RefIsNull,
            BrIf(1),
            Block(E),
            I32Const(0),
            LocalSet(RANK),
        ]);
        for (index, arg, weight) in [(LAYER, layer, 1), (APP, app, 2)] {
            self.compare(t, index, ITEM, arg, c);
            c.extend([
                If(E),
                LocalGet(RANK),
                I32Const(weight),
                I32Add,
                LocalSet(RANK),
                Else,
            ]);
            field(t, index, ITEM, c);
            c.extend([RefIsNull, I32Eqz, BrIf(1), End]);
        }
        c.extend([
            LocalGet(RANK),
            LocalGet(BEST),
            I32GtS,
            If(E),
            LocalGet(ITEM),
            LocalSet(CHOSEN),
            LocalGet(RANK),
            LocalTee(BEST),
            I32Const(3),
            I32Eq,
            BrIf(3),
            End,
            End,
        ]);
        field(t, NEXT, ITEM, c);
        c.extend([LocalSet(ITEM), Br(0), End, End]);
    }

    fn link(&self, head: u32, prior: u32, ty: u32, next: u32, value: u32, c: &mut Code) {
        c.extend([
            LocalGet(prior),
            RefIsNull,
            If(E),
            LocalGet(0),
            cast(self.factory),
            LocalGet(value),
            store(self.factory, head),
            Else,
            LocalGet(prior),
            cast(ty),
            LocalGet(value),
            store(ty, next),
            End,
        ]);
    }
    fn watch(&self, l: &mut Linker<impl Read + Seek>, c: &mut Code) {
        c.extend([LocalGet(3), RefIsNull, I32Eqz, If(E)]);
        field(self.factory, WATCHES, 0, c);
        c.extend([
            LocalSet(WATCH),
            Block(E),
            Loop(E),
            LocalGet(WATCH),
            RefIsNull,
            BrIf(1),
        ]);
        field(self.watch, LISTENER, WATCH, c);
        c.extend([LocalGet(3), RefEq]);
        self.compare(self.watch, LAYER, WATCH, 1, c);
        c.push(I32And);
        self.compare(self.watch, APP, WATCH, 2, c);
        c.extend([I32And, BrIf(2)]);
        field(self.watch, FOLLOWING, WATCH, c);
        c.extend([LocalSet(WATCH), Br(0), End, End]);
        l.publish_shared_object(3, c);
        c.extend([
            LocalGet(0),
            cast(self.factory),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            LocalGet(CHOSEN),
        ]);
        field(self.factory, WATCHES, 0, c);
        c.extend([StructNew(self.watch), store(self.factory, WATCHES), End]);
    }

    // Detach the entire changed set before invoking application callbacks.
    // A listener may immediately reacquire a provider and register again.
    fn notify<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
        self.walk_watches(false, l, c)?;
        c.extend([Block(E), Loop(E), LocalGet(PENDING), RefIsNull, BrIf(1)]);
        for i in [LISTENER, LAYER, APP] {
            field(self.watch, i, PENDING, c);
        }
        c.push(Call(virtual_call(
            Builtin::Sasl(RegistrationListener),
            "notify",
            "(Ljava/lang/String;Ljava/lang/String;)V",
            l,
        )?));
        field(self.watch, FOLLOWING, PENDING, c);
        c.extend([LocalSet(PENDING), Br(0), End, End]);
        Ok(())
    }
    fn walk_watches<R: Read + Seek>(
        &self,
        detach: bool,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<()> {
        let t = self.watch;
        field(self.factory, WATCHES, 0, c);
        c.extend([
            LocalSet(WATCH),
            Block(E),
            Loop(E),
            LocalGet(WATCH),
            RefIsNull,
            BrIf(1),
        ]);
        field(t, FOLLOWING, WATCH, c);
        c.push(LocalSet(TEMP));
        if detach {
            field(t, LISTENER, WATCH, c);
            c.extend([LocalGet(1), RefEq]);
            for (idx, arg) in [(LAYER, 2), (APP, 3)] {
                c.extend([LocalGet(arg), RefIsNull]);
                self.compare(t, idx, WATCH, arg, c);
                c.extend([I32Or, I32And]);
            }
        } else {
            field(t, LAYER, WATCH, c);
            c.push(LocalSet(QUERY_LAYER));
            field(t, APP, WATCH, c);
            c.push(LocalSet(QUERY_APP));
            self.select(QUERY_LAYER, QUERY_APP, c);
            field(t, OBSERVED, WATCH, c);
            c.extend([LocalGet(CHOSEN), RefEq, I32Eqz]);
        }
        c.push(If(E));
        self.link(WATCHES, PREVIOUS, t, FOLLOWING, TEMP, c);
        if detach {
            field(t, OBSERVED, WATCH, c);
            c.extend([LocalTee(ITEM), RefIsNull, I32Eqz, If(E)]);
            self.append(true, l, c)?;
            c.push(End);
        } else {
            c.extend([
                LocalGet(WATCH),
                cast(t),
                LocalGet(PENDING),
                store(t, FOLLOWING),
                LocalGet(WATCH),
                LocalSet(PENDING),
            ]);
        }
        c.extend([
            Else,
            LocalGet(WATCH),
            LocalSet(PREVIOUS),
            End,
            LocalGet(TEMP),
            LocalSet(WATCH),
            Br(0),
            End,
            End,
        ]);
        Ok(())
    }
    fn append<R: Read + Seek>(&self, unique: bool, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
        if unique {
            c.push(LocalGet(RESULT));
            field(self.registration, ID, ITEM, c);
            c.extend([
                Call(virtual_call(LIST, "contains", "(Ljava/lang/Object;)Z", l)?),
                I32Eqz,
                If(E),
            ]);
        }
        c.push(LocalGet(RESULT));
        field(self.registration, ID, ITEM, c);
        c.extend([
            Call(virtual_call(LIST, "add", "(Ljava/lang/Object;)Z", l)?),
            Drop,
        ]);
        if unique {
            c.push(End);
        }
        Ok(())
    }
}

pub(in crate::wasm::bytecode::sasl) fn emit<R: Read + Seek>(
    method: Method,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if method.owner == AuthRegistration {
        match method.name {
            "getMessageLayer" => field(class, LAYER, 0, c),
            "getAppContext" => field(class, APP, 0, c),
            "getDescription" => field(class, DESCRIPTION, 0, c),
            "isPersistent" => c.push(I32Const(0)),
            _ => unreachable!(),
        }
        return Ok(vec![]);
    }
    let name = method.name;
    if matches!(name, "<init>" | "refresh") {
        return Ok(vec![]);
    }
    if matches!(name, "registerServerAuthModule" | "removeServerAuthModule") {
        return super::module::registration(name == "registerServerAuthModule", l, c);
    }
    if name == "registerConfigProvider" && method.desc.starts_with("(Ljava/lang/String;") {
        throw(Builtin::UnsupportedOperationException, l, c);
        return Ok(vec![]);
    }
    let table = Table {
        factory: class,
        registration: ty(AuthRegistration, l),
        watch: ty(AuthWatch, l),
        equals: static_call(
            class,
            Builtin::Objects,
            "equals",
            "(Ljava/lang/Object;Ljava/lang/Object;)Z",
            l,
        )?,
    };
    let t = table.registration;
    let arguments = 1 + method.desc.split(')').next().unwrap().matches(';').count();
    let mut locals = vec![PAYLOAD; BEST as usize - arguments];
    locals.extend([INT, INT]);
    if name == "getConfigProvider" {
        table.select(1, 2, c);
        table.watch(l, c);
        c.extend([LocalGet(CHOSEN), RefIsNull, If(E), NIL, Return, End]);
        field(t, PROVIDER, CHOSEN, c);
        return Ok(locals);
    }
    let array = matches!(name, "getRegistrationIDs" | "detachListener");
    if array {
        let (list, new) = constructor(class, LIST, "()V", l)?;
        c.extend([StructNewDefault(list), LocalTee(RESULT), Call(new)]);
    }
    if name == "detachListener" {
        table.walk_watches(true, l, c)?;
    } else {
        field(class, ENTRIES, 0, c);
        c.extend([
            LocalSet(ITEM),
            Block(E),
            Loop(E),
            LocalGet(ITEM),
            RefIsNull,
            BrIf(1),
        ]);
        match name {
            "getRegistrationIDs" => {
                c.extend([LocalGet(1), RefIsNull, LocalGet(1)]);
                field(t, PROVIDER, ITEM, c);
                c.extend([RefEq, I32Or, If(E)]);
                table.append(false, l, c)?;
                c.push(End);
            }
            "registerConfigProvider" => {
                table.compare(t, LAYER, ITEM, 2, c);
                table.compare(t, APP, ITEM, 3, c);
                c.extend([I32And, BrIf(1)]);
            }
            "getRegistrationContext" | "removeRegistration" => {
                table.compare(t, ID, ITEM, 1, c);
                c.push(BrIf(1));
            }
            _ => unreachable!(),
        }
        c.extend([LocalGet(ITEM), LocalSet(PRIOR)]);
        field(t, NEXT, ITEM, c);
        c.extend([LocalSet(ITEM), Br(0), End, End]);
    }
    if array {
        let strings = l.classes.load("[Ljava/lang/String;")?;
        c.extend([
            LocalGet(RESULT),
            I32Const(0),
            ArrayNewDefault(strings),
            Call(virtual_call(
                LIST,
                "toArray",
                "([Ljava/lang/Object;)[Ljava/lang/Object;",
                l,
            )?),
        ]);
        return Ok(locals);
    }
    match name {
        "getRegistrationContext" => {
            c.extend([LocalGet(ITEM), RefIsNull, If(E), NIL, Return, End]);
            // A snapshot must not retain a provider or the registration chain.
            for i in [LAYER, APP, DESCRIPTION] {
                field(t, i, ITEM, c);
            }
            c.extend([NIL, NIL, NIL, StructNew(t)]);
        }
        "removeRegistration" => {
            c.extend([LocalGet(ITEM), RefIsNull, If(E), I32Const(0), Return, End]);
            field(t, NEXT, ITEM, c);
            c.push(LocalSet(TEMP));
            table.link(ENTRIES, PRIOR, t, NEXT, TEMP, c);
            table.notify(l, c)?;
            c.push(I32Const(1));
        }
        "registerConfigProvider" => {
            l.publish_shared_object(1, c);
            c.extend([LocalGet(ITEM), RefIsNull, If(E), LocalGet(0), cast(class)]);
            field(class, SERIAL, 0, c);
            c.extend([I64Const(1), I64Add, store(class, SERIAL)]);
            field(class, SERIAL, 0, c);
            c.extend([
                Call(static_call(
                    class,
                    Builtin::String,
                    "valueOf",
                    "(J)Ljava/lang/String;",
                    l,
                )?),
                LocalSet(RESULT),
                Else,
            ]);
            field(t, ID, ITEM, c);
            c.push(LocalSet(RESULT));
            field(t, NEXT, ITEM, c);
            c.extend([
                LocalSet(TEMP),
                End,
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                LocalGet(1),
                LocalGet(RESULT),
                LocalGet(TEMP),
                StructNew(t),
                LocalSet(ITEM),
            ]);
            table.link(ENTRIES, PRIOR, t, NEXT, ITEM, c);
            table.notify(l, c)?;
            c.push(LocalGet(RESULT));
        }
        _ => unreachable!(),
    }
    Ok(locals)
}
