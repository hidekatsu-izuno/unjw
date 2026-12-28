//! Bind descriptor builders to the same field layout as parsed descriptors.
//! Builders own mutable sets and per-directive maps. Each build snapshots
//! all collections and adds java.base without mutating the builder.
use super::*;
use crate::wasm::bytecode::{collections::Class as C, compiler, documents::cast};
use Builtin::Collections as Coll;
use DirectiveKind::*;
use crate::wasm::bytecode::Code;
const EMPTY: BlockType = BlockType::Empty;
const VERSION: Builtin = Builtin::Language(Class::ModuleVersion);

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    New(i32),
    Build,
    Version(bool),
    Main,
    Packages,
    Uses,
    Directive(DirectiveKind, bool, bool, bool),
}
impl Op {
    runtime_methods! {
       [pub(super) fn] class, name, descriptor => Self;
       (Class::ModuleDescriptor,"newModule","(Ljava/lang/String;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::New(0),
       (Class::ModuleDescriptor,"newModule","(Ljava/lang/String;Ljava/util/Set;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::New(-1),
       (Class::ModuleDescriptor,"newOpenModule","(Ljava/lang/String;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::New(OPEN),
       (Class::ModuleDescriptor,"newAutomaticModule","(Ljava/lang/String;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::New(AUTOMATIC),
       (Class::ModuleBuilder,"version","(Ljava/lang/String;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::Version(true),
       (Class::ModuleBuilder,"version","(Ljava/lang/module/ModuleDescriptor$Version;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::Version(false),
       (Class::ModuleBuilder,"mainClass","(Ljava/lang/String;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::Main,
       (Class::ModuleBuilder,"packages","(Ljava/util/Set;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::Packages,
       (Class::ModuleBuilder,"uses","(Ljava/lang/String;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::Uses,
       (Class::ModuleBuilder,"build","()Ljava/lang/module/ModuleDescriptor;") => Self::Build,
       (Class::ModuleBuilder,"requires","(Ljava/lang/module/ModuleDescriptor$Requires;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::Directive(Requires,true,false,false),
       (Class::ModuleBuilder,"requires","(Ljava/lang/String;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::Directive(Requires,false,false,false),
       (Class::ModuleBuilder,"requires","(Ljava/util/Set;Ljava/lang/String;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::Directive(Requires,false,true,false),
       (Class::ModuleBuilder,"requires","(Ljava/util/Set;Ljava/lang/String;Ljava/lang/module/ModuleDescriptor$Version;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::Directive(Requires,false,true,true),
       (Class::ModuleBuilder,"exports","(Ljava/lang/module/ModuleDescriptor$Exports;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::Directive(Exports,true,false,false),
       (Class::ModuleBuilder,"exports","(Ljava/lang/String;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::Directive(Exports,false,false,false),
       (Class::ModuleBuilder,"exports","(Ljava/util/Set;Ljava/lang/String;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::Directive(Exports,false,true,false),
       (Class::ModuleBuilder,"exports","(Ljava/lang/String;Ljava/util/Set;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::Directive(Exports,false,false,true),
       (Class::ModuleBuilder,"exports","(Ljava/util/Set;Ljava/lang/String;Ljava/util/Set;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::Directive(Exports,false,true,true),
       (Class::ModuleBuilder,"opens","(Ljava/lang/module/ModuleDescriptor$Opens;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::Directive(Opens,true,false,false),
       (Class::ModuleBuilder,"opens","(Ljava/lang/String;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::Directive(Opens,false,false,false),
       (Class::ModuleBuilder,"opens","(Ljava/util/Set;Ljava/lang/String;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::Directive(Opens,false,true,false),
       (Class::ModuleBuilder,"opens","(Ljava/lang/String;Ljava/util/Set;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::Directive(Opens,false,false,true),
       (Class::ModuleBuilder,"opens","(Ljava/util/Set;Ljava/lang/String;Ljava/util/Set;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::Directive(Opens,false,true,true),
       (Class::ModuleBuilder,"provides","(Ljava/lang/module/ModuleDescriptor$Provides;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::Directive(Provides,true,false,false),
       (Class::ModuleBuilder,"provides","(Ljava/lang/String;Ljava/util/List;)Ljava/lang/module/ModuleDescriptor$Builder;") => Self::Directive(Provides,false,false,true),
    }
    pub(super) fn flags(self) -> u16 {
        if matches!(self, Self::New(_)) {
            STATIC
        } else {
            0
        }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<Vec<ValType>> {
        let arg = Builtin::IllegalArgumentException;
        let state = Builtin::IllegalStateException;
        match self {
            Self::New(flags) => {
                valid_name(0, false, l, c)?;
                let tmp = if flags == -1 { 2 } else { 1 };
                let builder = l.builtin_instance(Builtin::Language(Class::ModuleBuilder));
                c.extend([W::LocalGet(0), W::I32Const(0)]);
                if flags == -1 {
                    nonnull(1, l, c);
                    masks(ModifierClass::Module, l, c)?;
                    c.extend([
                        W::LocalTee(tmp + 1),
                        W::I32Const(AUTOMATIC),
                        W::I32And,
                        W::LocalGet(tmp + 1),
                        W::I32Const(AUTOMATIC),
                        W::I32Ne,
                        W::I32And,
                    ]);
                    reject(arg, l, c);
                    c.push(W::LocalGet(tmp + 1));
                } else {
                    c.push(W::I32Const(flags));
                }
                let (set, init) = collections::constructor(class, Coll(C::HashSet), "()V", l)?;
                for _ in 0..2 {
                    c.extend([
                        W::StructNewDefault(set),
                        W::LocalTee(tmp),
                        W::Call(init),
                        W::LocalGet(tmp),
                    ]);
                }
                c.extend([
                    W::RefNull(HeapType::EXTERN),
                    W::RefNull(NULL_REF),
                    W::RefNull(NULL_REF),
                ]);
                let (map, init) = collections::constructor(class, Coll(C::HashMap), "()V", l)?;
                for _ in 0..4 {
                    c.extend([
                        W::StructNewDefault(map),
                        W::LocalTee(tmp),
                        W::Call(init),
                        W::LocalGet(tmp),
                    ]);
                }
                c.push(W::StructNew(builder));
                return Ok(vec![PAYLOAD, ValType::I32]);
            }
            Self::Build => {
                let copy = factory(
                    Coll(C::Set),
                    "copyOf",
                    "(Ljava/util/Collection;)Ljava/util/Set;",
                    l,
                )?;
                let values = virtual_call(Coll(C::Map), "values", "()Ljava/util/Collection;", l)?;
                let req = l.builtin_instance(Builtin::Language(Class::ModuleDirective(Requires)));
                let (set, init) = collections::constructor(
                    class,
                    Coll(C::HashSet),
                    "(Ljava/util/Collection;)V",
                    l,
                )?;
                c.extend([W::StructNewDefault(set), W::LocalTee(1)]);
                field(class, FIRST_DIRECTIVE, 0, c);
                c.extend([W::Call(values), W::Call(init)]);
                let base = concat::word("java.base", l);
                c.push(W::Block(EMPTY));
                field(class, NAME, 0, c);
                c.extend([W::Call(base), W::Call(l.string_equals()), W::BrIf(0)]);
                field(class, FIRST_DIRECTIVE, 0, c);
                c.extend([
                    W::Call(base),
                    W::Call(virtual_call(
                        Coll(C::Map),
                        "containsKey",
                        "(Ljava/lang/Object;)Z",
                        l,
                    )?),
                    W::BrIf(0),
                    W::LocalGet(1),
                    W::Call(base),
                    W::I32Const(i32::from(crate::java::classfile::MANDATED)),
                    W::RefNull(NULL_REF),
                    W::I32Const(0),
                    W::ArrayNewDefault(l.classes.load("[Ljava/lang/Object;")?),
                    W::RefNull(NULL_REF),
                    W::StructNew(req),
                    W::Call(virtual_call(
                        Coll(C::Collection),
                        "add",
                        "(Ljava/lang/Object;)Z",
                        l,
                    )?),
                    W::Drop,
                    W::End,
                ]);
                for slot in 0..FIRST_DIRECTIVE {
                    field(class, slot, 0, c);
                    if matches!(slot, PACKAGES | USES) {
                        c.push(W::Call(copy));
                    }
                }
                c.extend([W::LocalGet(1), W::Call(copy)]);
                for slot in FIRST_DIRECTIVE + 1..FIRST_DIRECTIVE + 4 {
                    field(class, slot, 0, c);
                    c.extend([W::Call(values), W::Call(copy)]);
                }
                c.push(W::StructNew(
                    l.builtin_instance(Kind::Descriptor.implementation()),
                ));
                return Ok(vec![PAYLOAD]);
            }
            Self::Version(parse) => {
                nonnull(1, l, c);
                c.extend([W::LocalGet(0), cast(class), W::LocalGet(1)]);
                if parse {
                    c.push(W::Call(factory(
                        VERSION,
                        "parse",
                        "(Ljava/lang/String;)Ljava/lang/module/ModuleDescriptor$Version;",
                        l,
                    )?));
                }
                c.extend([
                    W::Call(virtual_call(
                        VERSION,
                        "toString",
                        "()Ljava/lang/String;",
                        l,
                    )?),
                    W::StructSet {
                        struct_type_index: class,
                        field_index: RAW_VERSION,
                    },
                ]);
            }
            Self::Main => {
                nonnull(1, l, c);
                valid_name(1, true, l, c)?;
                package(class, 1, l, c)?;
                c.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(1),
                    W::StructSet {
                        struct_type_index: class,
                        field_index: MAIN_CLASS,
                    },
                ]);
            }
            Self::Packages => {
                nonnull(1, l, c);
                c.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        Coll(C::Collection),
                        "toArray",
                        "()[Ljava/lang/Object;",
                        l,
                    )?),
                    W::LocalSet(2),
                ]);
                names(class, 2, 3, 4, false, false, l, c)?;
                field(class, PACKAGES, 0, c);
                c.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        Coll(C::Collection),
                        "addAll",
                        "(Ljava/util/Collection;)Z",
                        l,
                    )?),
                    W::Drop,
                    W::LocalGet(0),
                ]);
                return Ok(vec![PAYLOAD, ValType::I32, PAYLOAD]);
            }
            Self::Uses => {
                forbidden(class, AUTOMATIC, l, c);
                nonnull(1, l, c);
                valid_name(1, true, l, c)?;
                field(class, USES, 0, c);
                c.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        Coll(C::Collection),
                        "add",
                        "(Ljava/lang/Object;)Z",
                        l,
                    )?),
                    W::I32Eqz,
                ]);
                reject(state, l, c);
            }
            Self::Directive(kind, existing, mods, extra) => {
                let name = 1 + u32::from(mods);
                let tmp = name + 1 + u32::from(extra);
                let slot = FIRST_DIRECTIVE + kind as u32;
                let ty = l.builtin_instance(Builtin::Language(Class::ModuleDirective(kind)));
                match kind {
                    Requires | Exports => forbidden(class, AUTOMATIC, l, c),
                    Opens => forbidden(class, AUTOMATIC | OPEN, l, c),
                    Provides => {}
                }
                for i in 1..tmp {
                    nonnull(i, l, c);
                }
                if existing {
                    field(ty, 0, 1, c);
                } else {
                    c.push(W::LocalGet(name));
                }
                c.push(W::LocalSet(tmp));
                if !existing {
                    valid_name(tmp, kind == Provides, l, c)?;
                }
                if kind == Requires {
                    field(class, NAME, 0, c);
                    c.extend([W::LocalGet(tmp), W::Call(l.string_equals())]);
                    reject(arg, l, c);
                }
                field(class, slot, 0, c);
                c.extend([
                    W::LocalGet(tmp),
                    W::Call(virtual_call(
                        Coll(C::Map),
                        "containsKey",
                        "(Ljava/lang/Object;)Z",
                        l,
                    )?),
                ]);
                reject(state, l, c);
                if existing {
                    field(ty, 3, 1, c);
                    c.push(W::LocalSet(tmp + 1));
                } else if extra && kind != Requires {
                    c.extend([
                        W::LocalGet(name + 1),
                        W::Call(virtual_call(
                            Coll(C::Collection),
                            "toArray",
                            "()[Ljava/lang/Object;",
                            l,
                        )?),
                        W::LocalSet(tmp + 1),
                    ]);
                } else {
                    c.extend([
                        W::I32Const(0),
                        W::ArrayNewDefault(l.classes.load("[Ljava/lang/Object;")?),
                        W::LocalSet(tmp + 1),
                    ]);
                }
                if kind == Provides || extra && kind != Requires {
                    names(
                        class,
                        tmp + 1,
                        tmp + 2,
                        tmp + 3,
                        kind == Provides,
                        true,
                        l,
                        c,
                    )?;
                }
                if matches!(kind, Exports | Opens) {
                    field(class, PACKAGES, 0, c);
                    c.extend([
                        W::LocalGet(tmp),
                        W::Call(virtual_call(
                            Coll(C::Collection),
                            "add",
                            "(Ljava/lang/Object;)Z",
                            l,
                        )?),
                        W::Drop,
                    ]);
                }
                field(class, slot, 0, c);
                c.push(W::LocalGet(tmp));
                if existing {
                    c.push(W::LocalGet(1));
                } else {
                    c.push(W::LocalGet(tmp));
                    if mods {
                        masks(
                            match kind {
                                Requires => ModifierClass::Requires,
                                Opens => ModifierClass::Opens,
                                _ => ModifierClass::Exports,
                            },
                            l,
                            c,
                        )?;
                    } else {
                        c.push(W::I32Const(0));
                    }
                    if extra && kind == Requires {
                        c.extend([
                            W::LocalGet(name + 1),
                            W::Call(virtual_call(
                                VERSION,
                                "toString",
                                "()Ljava/lang/String;",
                                l,
                            )?),
                        ]);
                    } else {
                        c.push(W::RefNull(NULL_REF));
                    }
                    c.extend([W::LocalGet(tmp + 1), W::RefNull(NULL_REF), W::StructNew(ty)]);
                }
                c.extend([
                    W::Call(virtual_call(
                        Coll(C::Map),
                        "put",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                    W::Drop,
                    W::LocalGet(0),
                ]);
                return Ok(vec![PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD]);
            }
        }
        c.push(W::LocalGet(0));
        Ok(vec![])
    }
}

fn reject<R: Read + Seek>(exception: Builtin, l: &mut Linker<R>, c: &mut Code) {
    c.push(W::If(EMPTY));
    c.extend(exceptions::throw_new(l.exception(exception)));
    c.push(W::End);
}

fn forbidden<R: Read + Seek>(class: u32, bits: i32, l: &mut Linker<R>, c: &mut Code) {
    field(class, FLAGS, 0, c);
    c.extend([W::I32Const(bits), W::I32And]);
    reject(Builtin::IllegalStateException, l, c);
}

fn valid_name<R: Read + Seek>(
    local: u32,
    qualified: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    c.extend([
        W::LocalGet(local),
        W::Call(factory(
            Builtin::Compiler(compiler::Class::SourceVersion),
            "isName",
            "(Ljava/lang/CharSequence;)Z",
            l,
        )?),
        W::I32Eqz,
    ]);
    reject(Builtin::IllegalArgumentException, l, c);
    if qualified {
        c.extend([
            W::LocalGet(local),
            W::I32Const(46),
            W::Call(virtual_call(Builtin::String, "lastIndexOf", "(I)I", l)?),
            W::I32Const(0),
            W::I32LtS,
        ]);
        reject(Builtin::IllegalArgumentException, l, c);
        // JLS 3.8 restricts the type identifier, not the package components.
        let ends_with = virtual_call(Builtin::String, "endsWith", "(Ljava/lang/String;)Z", l)?;
        for (since, suffix) in [
            (10, ".var"),
            (14, ".yield"),
            (16, ".record"),
            (17, ".sealed"),
            (17, ".permits"),
        ] {
            if l.classes.target_release() >= since {
                c.extend([
                    W::LocalGet(local),
                    W::Call(concat::word(suffix, l)),
                    W::Call(ends_with),
                ]);
                reject(Builtin::IllegalArgumentException, l, c);
            }
        }
    }
    Ok(())
}

fn package<R: Read + Seek>(class: u32, local: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    field(class, PACKAGES, 0, c);
    c.extend([
        W::LocalGet(local),
        W::I32Const(0),
        W::LocalGet(local),
        W::I32Const(46),
        W::Call(virtual_call(Builtin::String, "lastIndexOf", "(I)I", l)?),
        W::Call(virtual_call(
            Builtin::String,
            "substring",
            "(II)Ljava/lang/String;",
            l,
        )?),
        W::Call(virtual_call(
            Coll(C::Collection),
            "add",
            "(Ljava/lang/Object;)Z",
            l,
        )?),
        W::Drop,
    ]);
    Ok(())
}

fn names<R: Read + Seek>(
    class: u32,
    arr: u32,
    index: u32,
    item: u32,
    providers: bool,
    nonempty: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let ty = l.classes.load("[Ljava/lang/Object;")?;
    if nonempty {
        c.extend([W::LocalGet(arr), cast(ty), W::ArrayLen, W::I32Eqz]);
        reject(Builtin::IllegalArgumentException, l, c);
    }
    for add in [false, true] {
        if add && !providers {
            break;
        }
        c.extend([
            W::LocalGet(arr),
            cast(ty),
            W::ArrayLen,
            W::LocalSet(index),
            W::Block(EMPTY),
            W::Loop(EMPTY),
            W::LocalGet(index),
            W::I32Eqz,
            W::BrIf(1),
            W::LocalGet(arr),
            cast(ty),
            W::LocalGet(index),
            W::I32Const(1),
            W::I32Sub,
            W::LocalTee(index),
            W::ArrayGet(ty),
            W::LocalSet(item),
        ]);
        if add {
            package(class, item, l, c)?;
        } else {
            nonnull(item, l, c);
            valid_name(item, providers, l, c)?;
        }
        c.extend([W::Br(0), W::End, W::End]);
    }
    Ok(())
}

fn masks<R: Read + Seek>(kind: ModifierClass, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let builtin = Builtin::Language(Class::ModuleModifier(kind));
    let ty = l.classes.load_builtin(builtin);
    c.extend([W::Call(l.initialize(ty)), W::I32Const(0)]);
    for (mask, name) in kind.masks().iter().zip(kind.names()) {
        c.extend([
            W::LocalGet(1),
            W::GlobalGet(l.object_constant(builtin, name).index),
            W::Call(virtual_call(
                Coll(C::Collection),
                "contains",
                "(Ljava/lang/Object;)Z",
                l,
            )?),
            W::I32Const(i32::from(*mask)),
            W::I32Mul,
            W::I32Or,
        ]);
    }
    Ok(())
}
