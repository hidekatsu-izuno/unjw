//! Fisher-Yates shuffling through the list's public mutation API.
use super::*;
use crate::wasm::bytecode::{
    Value, arrays,
    documents::{cast, nonnull, virtual_call},
    instant::static_call,
};

pub(super) const RANDOM: &str = "(Ljava/util/List;Ljava/util/Random;)V";
pub(super) const GENERATOR: &str = "(Ljava/util/List;Ljava/util/random/RandomGenerator;)V";

pub(super) fn emit<R: Read + Seek>(
    method: Method,
    class: u32,
    linker: &mut Linker<R>,
    mut code: Vec<W<'static>>,
) -> Result<Body> {
    let collections = Builtin::Collections(Class::Collections);
    let random = Builtin::Collections(Class::Random);
    if matches!(method, Method::Shuffle) {
        let (ty, init) = constructor(class, random, "()V", linker)?;
        let cached = linker.builtin_global("java/util/Collections/shuffleRandom", Value::Ref(ty));
        code.extend([
            W::GlobalGet(cached),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::StructNewDefault(ty),
            W::LocalTee(1),
            W::Call(init),
            W::LocalGet(1),
            W::GlobalSet(cached),
            W::End,
            W::LocalGet(0),
            W::GlobalGet(cached),
            W::Call(static_call(class, collections, "shuffle", RANDOM, linker)?),
            W::End,
        ]);
        return Ok(Body::new([PAYLOAD], code));
    }
    if matches!(method, Method::ShuffleRandom) && linker.classes.target_release() >= 21 {
        code.extend([
            W::LocalGet(0),
            W::LocalGet(1),
            W::Call(static_call(
                class,
                collections,
                "shuffle",
                GENERATOR,
                linker,
            )?),
            W::End,
        ]);
        return Ok(Body::new([], code));
    }
    const LIST: u32 = 0;
    const RNG: u32 = 1;
    const COUNT: u32 = 2;
    const SEQUENTIAL: u32 = 3;
    const OTHER: u32 = 4;
    const ARRAY: u32 = 5;
    const TEMP: u32 = 6;
    let owner = if matches!(method, Method::ShuffleGenerator) {
        Builtin::Collections(Class::RandomGenerator)
    } else {
        random
    };
    let draw = virtual_call(owner, "nextInt", "(I)I", linker)?;
    let list = Class::List.name();
    let size = interface_call(class, list, "size", "()I", linker)?;
    let copy = interface_call(class, list, "toArray", "()[Ljava/lang/Object;", linker)?;
    let cursor = interface_call(class, list, "listIterator", LIST_ITERATOR, linker)?;
    let next = interface_call(class, Class::Iterator.name(), "next", NEXT, linker)?;
    let set = interface_call(
        class,
        Class::ListIterator.name(),
        "set",
        ITERATOR_SET,
        linker,
    )?;
    let swap = static_call(class, collections, "swap", SWAP, linker)?;
    let array = linker.classes.load("[Ljava/lang/Object;")?;
    let marker = linker.classes.load(Class::RandomAccess.name())?;
    code.extend([
        W::LocalGet(LIST),
        W::Call(size),
        W::LocalTee(COUNT),
        W::I32Const(5),
        W::I32GeS,
        W::LocalGet(LIST),
    ]);
    linker.type_test(marker, &mut code);
    code.extend([
        W::I32Eqz,
        W::I32And,
        W::LocalTee(SEQUENTIAL),
        W::If(BlockType::Empty),
        W::LocalGet(LIST),
        W::Call(copy),
        W::LocalSet(ARRAY),
        W::End,
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(COUNT),
        W::I32Const(1),
        W::I32LeS,
        W::BrIf(1),
        W::LocalGet(RNG),
        W::LocalGet(COUNT),
        W::Call(draw),
        W::LocalSet(OTHER),
        W::LocalGet(COUNT),
        W::I32Const(1),
        W::I32Sub,
        W::LocalSet(COUNT),
        W::LocalGet(SEQUENTIAL),
        W::If(BlockType::Empty),
    ]);
    // A custom list or generator can violate the usual size/bound contracts.
    nonnull(ARRAY, linker, &mut code);
    let bounds = linker.exception(Builtin::ArrayIndexOutOfBoundsException);
    arrays::check_index(ARRAY, COUNT, bounds, &mut code);
    arrays::check_index(ARRAY, OTHER, bounds, &mut code);
    let slot = |index| [W::LocalGet(ARRAY), cast(array), W::LocalGet(index)];
    code.extend(slot(COUNT));
    code.extend([W::ArrayGet(array), W::LocalSet(TEMP)]);
    code.extend(slot(COUNT));
    code.extend(slot(OTHER));
    code.extend([W::ArrayGet(array), W::ArraySet(array)]);
    code.extend(slot(OTHER));
    code.extend([
        W::LocalGet(TEMP),
        W::ArraySet(array),
        W::Else,
        W::LocalGet(LIST),
        W::LocalGet(COUNT),
        W::LocalGet(OTHER),
        W::Call(swap),
        W::End,
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(SEQUENTIAL),
        W::If(BlockType::Empty),
        W::LocalGet(LIST),
        W::Call(cursor),
        W::LocalSet(TEMP),
        W::I32Const(0),
        W::LocalSet(COUNT),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(COUNT),
        W::LocalGet(ARRAY),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(TEMP),
        W::Call(next),
        W::Drop,
        W::LocalGet(TEMP),
    ]);
    code.extend(slot(COUNT));
    code.extend([
        W::ArrayGet(array),
        W::Call(set),
        W::LocalGet(COUNT),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(COUNT),
        W::Br(0),
        W::End,
        W::End,
        W::End,
        W::End,
    ]);
    Ok(Body::new(
        [ValType::I32, ValType::I32, ValType::I32, PAYLOAD, PAYLOAD],
        code,
    ))
}
