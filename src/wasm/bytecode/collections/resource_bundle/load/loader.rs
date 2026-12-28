//! Shared candidate cache for indexed, loader and Control lookups.

use super::*;

mod providers;

const ALTERNATE: u32 = 1;
const BASE_NAME_ARG: u32 = 2;
const LOCALE_ARG: u32 = 3;
const PARENT: u32 = 4;
const STATE: u32 = 5;
const LOADER: u32 = 6;
const ENTRY: u32 = 7;
const FOUND: u32 = 8;
const CLASS: u32 = 9;
const STREAM: u32 = 10;
const CAUGHT: u32 = 11;

const CACHE_BASE: u32 = 0;
const CACHE_LOCALE: u32 = 1;
const CACHE_VALUE: u32 = 2;
const CACHE_NEXT: u32 = 3;
const CACHE_LOADER: u32 = 4;
const CACHE_CALLER: u32 = 5;
const CACHE_FORMAT: u32 = 6;
const CACHE_TIME: u32 = 7;
const CACHE_TTL: u32 = 8;

const TTL: u32 = 13;
const FORMAT: u32 = 14;
const RELOAD: u32 = 15;
const TIME: u32 = 16;
const INITIAL_HEAD: u32 = 17;
const INITIAL_VALUE: u32 = 18;

// The entry is the owner of the host soft reference. A null handle
// denotes a negative lookup. A live handle returning null was cleared
// under pressure and must be reloaded, even with an unlimited TTL.
fn cached<R: Read + Seek>(
    entry: u32,
    row: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend(get(entry, CACHE_VALUE, row));
    code.push(W::Call(linker.import(Import::WeakGet)));
}

fn cache_value<R: Read + Seek>(entry: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(ENTRY),
        cast(entry),
        W::LocalGet(FOUND),
        W::LocalGet(ENTRY),
        W::RefNull(wasm_encoder::HeapType::EXTERN),
        W::Call(linker.import(Import::SoftReference)),
        set(entry, CACHE_VALUE),
    ]);
}

// Unnamed modules are identified by their defining loader, including when
// the caller explicitly asks a different loader to locate the bundle.
// Named modules use the linked module name literal. Java 8 has no caller key.
fn caller_key<R: Read + Seek>(scope: Scope, linker: &mut Linker<R>) -> Result<Vec<W<'static>>> {
    if linker.classes.target_release() < 9 {
        return Ok(vec![W::RefNull(NULL_REF)]);
    }
    let name = scope.caller_name(linker);
    if name.is_empty() {
        return scope.caller_loader(linker);
    }
    Ok(vec![W::Call(concat::word(&name, linker))])
}

pub(super) fn clear<R: Read + Seek>(
    scope: Scope,
    explicit: bool,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    const CURRENT: u32 = 1;
    const PREVIOUS: u32 = 2;
    const NEXT: u32 = 3;
    let mut code = Vec::new();
    let mut params = Vec::new();
    if explicit {
        params.push(Value::Ref(
            linker.classes.load_builtin(Builtin::ClassLoader),
        ));
        nonnull(0, linker, &mut code);
        let application = linker.application_loader();
        code.extend([
            W::LocalGet(0),
            W::Call(linker.loader(application)),
            W::RefEq,
            W::If(BlockType::Empty),
        ]);
    }
    code.push(W::Call(
        linker.clear_bundle_entries((!explicit).then_some(scope)),
    ));
    if explicit {
        code.push(W::End);
    }
    // Before modules, no-arg clearCache only targets the calling loader.
    // Later profiles evict all loader entries associated with the caller module.
    {
        let by_loader = explicit || linker.classes.target_release() < 9;
        if by_loader && !explicit {
            code.extend(scope.caller_loader(linker)?);
            code.push(W::LocalSet(0));
        }
        let entry = linker.builtin_instance(Builtin::Collections(BundleCacheEntry));
        let cache = linker.loader_bundle_cache(entry);
        code.extend([
            W::GlobalGet(cache),
            W::LocalSet(CURRENT),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(CURRENT),
            W::RefIsNull,
            W::BrIf(1),
        ]);
        code.extend(get(entry, CACHE_NEXT, CURRENT));
        code.push(W::LocalSet(NEXT));
        if by_loader {
            code.extend(get(entry, CACHE_LOADER, CURRENT));
            code.extend([W::LocalGet(0), W::RefEq]);
        } else {
            code.extend(get(entry, CACHE_CALLER, CURRENT));
            code.extend(caller_key(scope, linker)?);
            code.push(W::RefEq);
        }
        code.extend([
            W::If(BlockType::Empty),
            W::LocalGet(PREVIOUS),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::LocalGet(NEXT),
            W::GlobalSet(cache),
            W::Else,
            W::LocalGet(PREVIOUS),
            cast(entry),
            W::LocalGet(NEXT),
            set(entry, CACHE_NEXT),
            W::End,
            W::Else,
            W::LocalGet(CURRENT),
            W::LocalSet(PREVIOUS),
            W::End,
            W::LocalGet(NEXT),
            W::LocalSet(CURRENT),
            W::Br(0),
            W::End,
            W::End,
        ]);
    }
    code.push(W::End);
    let locals = vec![PAYLOAD; 4 - params.len()];
    Ok((
        Signature {
            params,
            result: None,
        },
        Body::new(locals, code),
    ))
}

fn matches_key<R: Read + Seek>(
    entry: u32,
    caller: &[W<'static>],
    [row, loader, base, locale]: [u32; 4],
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let equals = linker.string_equals();
    let locale_equals = virtual_call(LOCALE, "equals", LOCALE_EQUALS, linker)?;
    code.push(W::LocalGet(loader));
    code.extend(get(entry, CACHE_LOADER, row));
    code.push(W::RefEq);
    code.extend_from_slice(caller);
    code.extend(get(entry, CACHE_CALLER, row));
    code.extend([W::RefEq, W::I32And, W::LocalGet(base)]);
    code.extend(get(entry, CACHE_BASE, row));
    code.extend([W::Call(equals), W::I32And, W::LocalGet(locale)]);
    code.extend(get(entry, CACHE_LOCALE, row));
    code.extend([W::Call(locale_equals), W::I32And]);
    Ok(())
}

fn clock<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    linker.call(
        0,
        &MethodRef {
            class: Builtin::System.name().into(),
            name: "currentTimeMillis".into(),
            descriptor: "()J".into(),
        },
        false,
    )
}

// A valid exact hit bypasses even getFormats and getCandidateLocales. Check
// each parent before returning, since a parent may expire before its child.
// Classpath requests share argument slots 0..2 and scratch slots 4..6.
pub(super) fn exact_hit<R: Read + Seek>(
    scope: Scope,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const RESULT: u32 = 4;
    const ROW: u32 = 5;
    const TARGET: u32 = 6;
    let entry = linker.builtin_instance(Builtin::Collections(BundleCacheEntry));
    let cache = linker.loader_bundle_cache(entry);
    let bundle = linker.classes.load_builtin(BUNDLE);
    let empty = concat::word("", linker);
    let locale = linker.classes.load_builtin(LOCALE);
    code.push(W::Block(BlockType::Empty));
    // no_NO_NY is a fallback of nn_NO, even when requested by its legacy
    // name. A cached fallback must not outrank the Nynorsk candidates.
    code.push(W::Block(BlockType::Empty));
    for (slot, value) in [(3, "NY"), (2, "NO"), (0, "no")] {
        code.extend(get(locale, slot, 1));
        code.extend([
            W::Call(concat::word(value, linker)),
            W::Call(linker.string_equals()),
            W::I32Eqz,
            W::BrIf(0),
        ]);
    }
    code.extend([W::Br(1), W::End]);
    // A script-only candidate can also be an intermediate node in a
    // regional lookup, with a different parent (sr_Latn -> sr_ME).
    // Recompute the candidate path in this case. Individual entries remain
    // reusable when their parent matches, including implied Chinese regions.
    code.extend(get(locale, 1, 1)); // script
    code.extend([
        W::Call(empty),
        W::Call(linker.string_equals()),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    code.extend(get(locale, 2, 1)); // country
    code.extend([
        W::Call(empty),
        W::Call(linker.string_equals()),
        W::BrIf(1),
        W::End,
        W::GlobalGet(cache),
        W::LocalSet(ROW),
        W::Loop(BlockType::Empty),
        W::LocalGet(ROW),
        W::RefIsNull,
        W::BrIf(1),
        W::LocalGet(TARGET),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    let caller = caller_key(scope, linker)?;
    matches_key(entry, &caller, [ROW, 2, 0, 1], linker, code)?;
    code.push(W::Else);
    cached(entry, ROW, linker, code);
    code.extend([
        W::LocalGet(TARGET),
        W::RefEq,
        W::End,
        W::If(BlockType::Empty),
    ]);
    code.extend(get(entry, CACHE_TTL, ROW));
    code.extend([
        W::I64Const(-2),
        W::I64Ne,
        W::If(BlockType::Empty),
        W::Call(clock(linker)?),
    ]);
    code.extend(get(entry, CACHE_TIME, ROW));
    code.push(W::I64Sub);
    code.extend(get(entry, CACHE_TTL, ROW));
    code.extend([
        W::I64GeS,
        W::BrIf(3),
        W::End,
        W::LocalGet(TARGET),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    cached(entry, ROW, linker, code);
    code.extend([
        W::LocalTee(RESULT),
        W::RefIsNull,
        W::BrIf(3),
        W::LocalGet(RESULT),
        W::LocalSet(TARGET),
        W::End,
    ]);
    code.extend(get(bundle, BUNDLE_PARENT, TARGET));
    code.extend([
        W::LocalTee(TARGET),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(RESULT),
        W::Return,
        W::End,
        W::GlobalGet(cache),
        W::LocalSet(ROW),
        W::Br(1),
        W::End,
    ]);
    code.extend(get(entry, CACHE_NEXT, ROW));
    code.extend([W::LocalSet(ROW), W::Br(0), W::End, W::End]);
    Ok(())
}

// Class initialization and Control callbacks can yield to another task,
// or recursively load the same candidate on this thread. Do not hold a
// lock across application code. Preserve the first published live value.
// No application callback or scheduler yield occurs between this check
// and publication under the cooperative scheduler.
fn check_publication<R: Read + Seek>(
    entry: u32,
    cache: u32,
    caller: &[W<'static>],
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    // Reuse the dead class and stream temporaries.
    const ROW: u32 = CLASS;
    const WINNER: u32 = STREAM;
    code.extend([
        W::Block(BlockType::Empty),
        W::LocalGet(TTL),
        W::I64Const(-1),
        W::I64Eq,
        W::BrIf(0),
        W::GlobalGet(cache),
        W::LocalTee(ROW),
        W::LocalGet(INITIAL_HEAD),
        W::RefEq,
        W::If(BlockType::Empty),
        W::LocalGet(ENTRY),
        W::RefIsNull,
        W::BrIf(1),
        W::LocalGet(ENTRY),
        W::LocalSet(ROW),
        W::Else,
        // clearCache may also have unlinked an expired row.
        W::RefNull(NULL_REF),
        W::LocalSet(ENTRY),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(ROW),
        W::RefIsNull,
        W::BrIf(3),
    ]);
    matches_key(
        entry,
        caller,
        [ROW, LOADER, BASE_NAME_ARG, LOCALE_ARG],
        linker,
        code,
    )?;
    code.push(W::BrIf(1));
    code.extend(get(entry, CACHE_NEXT, ROW));
    code.extend([
        W::LocalSet(ROW),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(ROW),
        W::LocalSet(ENTRY),
        W::End,
    ]);
    cached(entry, ROW, linker, code);
    code.extend([
        W::LocalTee(WINNER),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(WINNER),
        W::LocalGet(INITIAL_VALUE),
        W::RefEq,
        W::BrIf(0),
        W::LocalGet(WINNER),
        W::Return,
        W::End,
    ]);
    Ok(())
}

pub(in crate::wasm::bytecode) fn candidate<R: Read + Seek>(
    scope: Scope,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let string = linker.runtime_string();
    let locale = linker.classes.load_builtin(LOCALE);
    let bundle = linker.classes.load_builtin(BUNDLE);
    let failure = linker.classes.load_builtin(FAILURE);
    let loader = linker.classes.load_builtin(Builtin::ClassLoader);
    let entry = linker.builtin_instance(Builtin::Collections(BundleCacheEntry));
    let cache = linker.bundle_cache(scope, entry);
    let caller = caller_key(scope, linker)?;
    let mut code = vec![
        W::Block(BlockType::Empty),
        W::GlobalGet(cache),
        W::LocalTee(INITIAL_HEAD),
        W::LocalSet(ENTRY),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(ENTRY),
        W::RefIsNull,
        W::BrIf(1),
    ];
    matches_key(
        entry,
        &caller,
        [ENTRY, LOADER, BASE_NAME_ARG, LOCALE_ARG],
        linker,
        &mut code,
    )?;
    code.push(W::If(BlockType::Empty));
    let controlled = matches!(scope, Scope::Controlled(_));
    let clock = if matches!(
        scope,
        Scope::Archive | Scope::Controlled(_) | Scope::Explicit(None) | Scope::Defined(_)
    ) {
        Some(clock(linker)?)
    } else {
        None
    };
    cached(entry, ENTRY, linker, &mut code);
    code.extend([W::LocalTee(INITIAL_VALUE), W::LocalTee(FOUND), W::RefIsNull]);
    code.extend(get(entry, CACHE_VALUE, ENTRY));
    code.extend([W::RefIsNull, W::I32Eqz, W::I32And, W::BrIf(2)]);
    // Named modules have no TTL, but still need the same parent check.
    // Rebuild a mismatched child rather than mutating a published bundle.
    code.extend([
        W::LocalGet(FOUND),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    code.extend(get(bundle, BUNDLE_PARENT, FOUND));
    code.extend([
        W::LocalGet(PARENT),
        W::RefEq,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::LocalSet(FOUND),
        W::Br(4),
        W::End,
        W::End,
    ]);
    if let Some(now) = clock {
        check_expiration(entry, now, controlled, linker, &mut code)?;
    }
    code.extend([W::LocalGet(FOUND), W::Return, W::End]);
    code.extend(get(entry, CACHE_NEXT, ENTRY));
    code.extend([W::LocalSet(ENTRY), W::Br(0), W::End, W::End]);

    code.push(W::Block(BlockType::Empty));
    if controlled {
        try_formats(linker, &mut code)?;
    } else if !matches!(scope, Scope::Explicit(_) | Scope::Defined(_)) {
        indexed(scope, linker, &mut code)?;
    } else {
        for properties in [false, true] {
            for name in [BASE, ALTERNATE] {
                if name == ALTERNATE {
                    code.extend([
                        W::LocalGet(name),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                    ]);
                }
                code.push(W::Block(BlockType::Empty));
                exceptions::open_catch(&mut code);
                if properties {
                    read_properties(name, RELOAD, linker, &mut code)?;
                } else {
                    instantiate(name, linker, &mut code)?;
                }
                code.push(W::Br(2));
                exceptions::close_catch(&mut code);
                code.push(W::LocalSet(CAUGHT));
                remember_failure(!properties, linker, &mut code);
                code.push(W::End);
                code.extend([W::LocalGet(FOUND), W::RefIsNull, W::I32Eqz]);
                if name == ALTERNATE {
                    code.extend([W::BrIf(1), W::End]);
                } else {
                    code.push(W::BrIf(0));
                }
            }
        }
    }
    // A null cache value represents an exhausted candidate, including
    // unsuccessful class and properties lookups.
    code.extend([
        W::End,
        W::LocalGet(FOUND),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    // Named-module loading assigns the locale but preserves the bundle's own name.
    if !matches!(scope, Scope::Module { .. }) {
        code.extend([
            W::LocalGet(FOUND),
            cast(bundle),
            W::LocalGet(BASE_NAME_ARG),
            set(bundle, BASE_NAME),
        ]);
    }
    code.extend([
        W::LocalGet(FOUND),
        cast(bundle),
        W::LocalGet(LOCALE_ARG),
        set(bundle, BUNDLE_LOCALE),
    ]);
    code.extend(get(bundle, BUNDLE_PARENT, FOUND));
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(FOUND),
        cast(bundle),
        W::LocalGet(PARENT),
        set(bundle, BUNDLE_PARENT),
        W::End,
        W::End,
    ]);
    code.push(W::End);
    if controlled {
        code.extend([
            W::LocalGet(0),
            W::LocalGet(BASE_NAME_ARG),
            W::LocalGet(LOCALE_ARG),
            W::Call(virtual_call(
                super::super::control::CONTROL,
                "getTimeToLive",
                "(Ljava/lang/String;Ljava/util/Locale;)J",
                linker,
            )?),
            W::LocalTee(TTL),
            W::I64Const(-2),
            W::I64LtS,
            W::If(BlockType::Empty),
        ]);
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::IllegalArgumentException),
        ));
        code.extend([
            W::End,
            W::Call(clock.expect("control clock")),
            W::LocalSet(TIME),
        ]);
    } else {
        code.extend([W::I64Const(-2), W::LocalSet(TTL)]);
    }
    check_publication(entry, cache, &caller, linker, &mut code)?;
    // Only a cache shared across images can expose a new receiver. Publishing
    // a module-local class would route its overrides through a different image.
    if !matches!(scope, Scope::Module { .. } | Scope::Named(_)) {
        linker.publish_shared_object(FOUND, &mut code);
    }
    {
        code.extend([
            W::LocalGet(ENTRY),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        // Replace an expired or reclaimed row in place, preserving the cache chain.
        cache_value(entry, linker, &mut code);
        for (field, local) in [(CACHE_FORMAT, FORMAT), (CACHE_TIME, TIME), (CACHE_TTL, TTL)] {
            code.extend([
                W::LocalGet(ENTRY),
                cast(entry),
                W::LocalGet(local),
                set(entry, field),
            ]);
        }
        code.extend([
            W::LocalGet(FOUND),
            W::Return,
            W::End,
            W::LocalGet(TTL),
            W::I64Const(-1),
            W::I64Eq,
            W::If(BlockType::Empty),
            W::LocalGet(FOUND),
            W::Return,
            W::End,
        ]);
    }
    code.extend([
        W::LocalGet(BASE_NAME_ARG),
        W::LocalGet(LOCALE_ARG),
        W::RefNull(wasm_encoder::HeapType::EXTERN),
        W::GlobalGet(cache),
        W::LocalGet(LOADER),
    ]);
    code.extend(caller);
    code.extend([W::LocalGet(FORMAT), W::LocalGet(TIME), W::LocalGet(TTL)]);
    code.extend([W::StructNew(entry), W::LocalSet(ENTRY)]);
    cache_value(entry, linker, &mut code);
    code.extend([
        W::LocalGet(ENTRY),
        cast(entry),
        W::GlobalSet(cache),
        W::LocalGet(FOUND),
        W::End,
    ]);
    let mut locals = vec![PAYLOAD; 5];
    locals.extend([
        ValType::I32,
        ValType::I64,
        PAYLOAD,
        ValType::I32,
        ValType::I64,
        PAYLOAD,
        PAYLOAD,
    ]);
    let (first, second) = if controlled {
        (
            linker.classes.load_builtin(super::super::control::CONTROL),
            linker.classes.load_builtin(Builtin::Collections(List)),
        )
    } else {
        (string, string)
    };
    Ok((
        Signature {
            params: vec![
                Value::Ref(first),
                Value::Ref(second),
                Value::Ref(string),
                Value::Ref(locale),
                Value::Ref(bundle),
                Value::Ref(failure),
                Value::Ref(loader),
            ],
            result: Some(Value::Ref(bundle)),
        },
        Body::new(locals, code),
    ))
}

fn instantiate<R: Read + Seek>(
    name: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let load = virtual_call(
        Builtin::ClassLoader,
        "loadClass",
        "(Ljava/lang/String;)Ljava/lang/Class;",
        linker,
    )?;
    let assignable = virtual_call(
        Builtin::Class,
        "isAssignableFrom",
        "(Ljava/lang/Class;)Z",
        linker,
    )?;
    let bundle = linker.classes.load_builtin(BUNDLE);
    let get_name = virtual_call(Builtin::Class, "getName", "()Ljava/lang/String;", linker)?;
    code.extend([
        W::LocalGet(LOADER),
        W::LocalGet(name),
        W::Call(load),
        W::LocalSet(CLASS),
        W::Call(linker.class_mirror(bundle).1),
        W::LocalGet(CLASS),
        W::Call(assignable),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(CLASS),
        W::Call(get_name),
        W::Call(concat::word(" cannot be cast to ResourceBundle", linker)),
        W::Call(linker.concatenate_strings(2)),
        W::LocalSet(CAUGHT),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::ClassCastException),
        W::LocalGet(CAUGHT),
        code,
    );
    code.extend([W::End, W::Block(BlockType::Empty)]);
    for source in linker.bundle_entries(Scope::Archive)? {
        let Source::Class(class) = source.source else {
            continue;
        };
        let class_name = linker.classes.name(class).to_owned();
        linker.allocate(class, &class_name)?;
        let method = MethodRef {
            class: class_name,
            name: "<init>".into(),
            descriptor: "()V".into(),
        };
        let initialize = linker
            .construct(class, &method, class, class)?
            .context("resource bundle requires its no-arg constructor")?;
        code.extend([
            W::LocalGet(CLASS),
            W::Call(linker.class_mirror(class).1),
            W::RefEq,
            W::If(BlockType::Empty),
            W::Call(linker.initialize(class)),
            W::StructNewDefault(class),
            W::LocalTee(FOUND),
            W::Call(initialize),
            W::Br(1),
            W::End,
        ]);
    }
    code.extend([
        W::LocalGet(CLASS),
        W::Call(linker.bundle_constructor()),
        W::LocalSet(FOUND),
        W::End,
    ]);
    Ok(())
}

// A loader can return a class defined after the catalogue was built. Share
// this cold path between Control.newBundle and the default search.
pub(in crate::wasm::bytecode) fn bundle_constructor<R: Read + Seek>(
    dynamic: bool,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let bundle = linker.classes.load_builtin(BUNDLE);
    let signature = Signature {
        params: vec![Value::Ref(linker.classes.load_builtin(Builtin::Class))],
        result: Some(Value::Ref(bundle)),
    };
    let mut code = Vec::new();
    if dynamic {
        let (lookup, construct) = linker.no_arg_constructor(bundle, true)?;
        exceptions::open_catch(&mut code);
        code.extend([
            W::LocalGet(0),
            W::RefNull(NULL_REF),
            W::Call(lookup),
            W::RefNull(NULL_REF),
            W::Call(construct),
            W::Return,
        ]);
        exceptions::close_catch(&mut code);
        code.push(W::LocalTee(1));
        let missing = linker.exception(Builtin::NoSuchMethodException);
        linker.type_test(missing, &mut code);
        code.extend([
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::Throw(exceptions::TAG),
            W::End,
        ]);
    }
    let get_name = virtual_call(Builtin::Class, "getName", "()Ljava/lang/String;", linker)?;
    code.extend([
        W::Call(concat::word(
            "public no-arg constructor does not exist in ",
            linker,
        )),
        W::LocalGet(0),
        W::Call(get_name),
        W::Call(linker.concatenate_strings(2)),
        W::LocalSet(1),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::InstantiationException),
        W::LocalGet(1),
        &mut code,
    );
    code.push(W::End);
    Ok((signature, Body::new([PAYLOAD], code)))
}

fn read_properties<R: Read + Seek>(
    name: u32,
    reload: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let bundle = linker.classes.load_builtin(BUNDLE);
    let (property, initialize) = constructor(
        bundle,
        Builtin::Collections(PropertyResourceBundle),
        "(Ljava/io/InputStream;)V",
        linker,
    )?;
    let replace = virtual_call(Builtin::String, "replace", "(CC)Ljava/lang/String;", linker)?;
    let modern = linker.classes.target_release() >= 9;
    let close = virtual_call(Builtin::InputStream, "close", "()V", linker)?;
    code.push(W::Block(BlockType::Empty));
    super::super::control::reject_url(name, linker, code)?;
    code.push(W::BrIf(0));
    code.extend([
        W::LocalGet(name),
        W::I32Const(i32::from(b'.')),
        W::I32Const(i32::from(b'/')),
        W::Call(replace),
        W::Call(concat::word(".properties", linker)),
        W::Call(linker.concatenate_strings(2)),
        W::LocalSet(STREAM),
    ]);
    // Java 8 normally uses getResourceAsStream. A reload must open a
    // connection explicitly on every release to bypass URL caches.
    if !modern {
        code.extend([W::LocalGet(reload), W::If(BlockType::Empty)]);
    }
    code.extend([
        W::LocalGet(LOADER),
        W::LocalGet(STREAM),
        W::Call(virtual_call(
            Builtin::ClassLoader,
            "getResource",
            "(Ljava/lang/String;)Ljava/net/URL;",
            linker,
        )?),
        W::LocalTee(STREAM),
        W::RefIsNull,
        W::BrIf(u32::from(!modern)),
        W::LocalGet(STREAM),
        W::Call(virtual_call(
            Builtin::Url,
            "openConnection",
            "()Ljava/net/URLConnection;",
            linker,
        )?),
        W::LocalSet(STREAM),
    ]);
    code.extend([
        W::LocalGet(reload),
        W::If(BlockType::Empty),
        W::LocalGet(STREAM),
        W::I32Const(0),
        W::Call(virtual_call(
            Builtin::UrlConnection,
            "setUseCaches",
            "(Z)V",
            linker,
        )?),
        W::End,
    ]);
    code.extend([
        W::LocalGet(STREAM),
        W::Call(virtual_call(
            Builtin::UrlConnection,
            "getInputStream",
            "()Ljava/io/InputStream;",
            linker,
        )?),
        W::LocalSet(STREAM),
    ]);
    if !modern {
        code.push(W::Else);
        code.extend([
            W::LocalGet(LOADER),
            W::LocalGet(STREAM),
            W::Call(virtual_call(
                Builtin::ClassLoader,
                "getResourceAsStream",
                "(Ljava/lang/String;)Ljava/io/InputStream;",
                linker,
            )?),
            W::LocalSet(STREAM),
            W::End,
        ]);
    }
    code.extend([W::LocalGet(STREAM), W::RefIsNull, W::BrIf(0)]);
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    code.extend([
        W::StructNewDefault(property),
        W::LocalTee(CLASS),
        W::LocalGet(STREAM),
        W::Call(initialize),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalSet(CAUGHT),
        W::LocalGet(STREAM),
        W::Call(close),
        W::LocalGet(CAUGHT),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(STREAM),
        W::Call(close),
        W::LocalGet(CLASS),
        W::LocalSet(FOUND),
        W::End,
    ]);
    Ok(())
}

fn remember_failure<R: Read + Seek>(
    class: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let failure = linker.classes.load_builtin(FAILURE);
    let exception = linker.exception(Builtin::Exception);
    let linkage = linker.exception(Builtin::LinkageError);
    code.push(W::LocalGet(CAUGHT));
    linker.type_test(exception, code);
    code.push(W::LocalGet(CAUGHT));
    linker.type_test(linkage, code);
    code.extend([
        W::I32Or,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(CAUGHT),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    if class {
        code.push(W::LocalGet(CAUGHT));
        let missing = linker.classes.load_builtin(Builtin::ClassNotFoundException);
        linker.type_test(missing, code);
        code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    }
    code.extend(get(failure, 0, STATE));
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(STATE),
        cast(failure),
        W::LocalGet(CAUGHT),
        set(failure, 0),
        W::End,
    ]);
    if class {
        code.push(W::End);
    }
}

// Keep the scratch slots of instantiate/read_properties aligned with candidate().
pub(in crate::wasm::bytecode::collections::resource_bundle) fn new_bundle<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    nonnull(3, linker, code);
    nonnull(4, linker, code);
    code.extend([
        W::LocalGet(4),
        W::LocalSet(LOADER),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(virtual_call(
            super::super::control::CONTROL,
            "toBundleName",
            "(Ljava/lang/String;Ljava/util/Locale;)Ljava/lang/String;",
            linker,
        )?),
        W::LocalSet(ENTRY),
    ]);
    nonnull(ENTRY, linker, code);
    let aliases = linker.classes.target_release() >= 17;
    let equals = linker.string_equals();
    if aliases {
        code.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    }
    code.extend([
        W::LocalGet(3),
        W::Call(concat::word("java.class", linker)),
        W::Call(equals),
        W::If(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    instantiate(ENTRY, linker, code)?;
    code.extend([W::LocalGet(FOUND), W::Return]);
    exceptions::close_catch(code);
    code.push(W::LocalTee(CAUGHT));
    let missing = linker.exception(Builtin::ClassNotFoundException);
    linker.type_test(missing, code);
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(CAUGHT),
        W::Throw(exceptions::TAG),
        W::End,
        W::Else,
        W::LocalGet(3),
        W::Call(concat::word("java.properties", linker)),
        W::Call(equals),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Call(concat::word("unknown format: ", linker)),
        W::LocalGet(3),
        W::Call(linker.concatenate_strings(2)),
        W::LocalSet(CAUGHT),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::LocalGet(CAUGHT),
        code,
    );
    code.push(W::End);
    read_properties(ENTRY, 5, linker, code)?;
    code.extend([
        W::LocalGet(FOUND),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(FOUND),
        W::Return,
        W::End,
        W::End,
    ]);
    let mut locals = vec![PAYLOAD; 6];
    if aliases {
        super::super::provider::retry_alternate(ENTRY, 12, linker, code)?;
        locals.push(ValType::I32);
    }
    code.push(W::RefNull(NULL_REF));
    Ok(locals)
}

// In the controlled path slots 0 and 1 hold the policy and its format list.
fn try_formats<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    use crate::wasm::bytecode::collections::set::call;
    const INDEX: u32 = 12;
    let size = call(linker, List, "size", "()I")?;
    let item = call(linker, List, "get", "(I)Ljava/lang/Object;")?;
    let new = virtual_call(
        super::super::control::CONTROL,
        "newBundle",
        "(Ljava/lang/String;Ljava/util/Locale;Ljava/lang/String;Ljava/lang/ClassLoader;Z)Ljava/util/ResourceBundle;",
        linker,
    )?;
    code.extend([
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(1),
        W::Call(size),
        W::I32GeU,
        W::BrIf(1),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(BASE_NAME_ARG),
        W::LocalGet(LOCALE_ARG),
        W::LocalGet(1),
        W::LocalGet(INDEX),
        W::Call(item),
        W::LocalTee(FORMAT),
        W::LocalGet(LOADER),
        W::LocalGet(RELOAD),
        W::Call(new),
        W::LocalSet(FOUND),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.push(W::LocalSet(CAUGHT));
    remember_failure(false, linker, code);
    code.extend([
        W::End,
        W::LocalGet(FOUND),
        W::RefIsNull,
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
    ]);
    Ok(())
}

// Inside the matching row's if, loop and search block, branch 2 rebuilds
// the candidate and branch 3 retains the bundle and renews its lifetime.
fn check_expiration<R: Read + Seek>(
    entry: u32,
    now: u32,
    controlled: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use super::super::control::{CONTROL, NEEDS_RELOAD};
    let check = virtual_call(CONTROL, "needsReload", NEEDS_RELOAD, linker)?;
    code.extend(get(entry, CACHE_TTL, ENTRY));
    code.extend([
        W::LocalTee(TTL),
        W::I64Const(-1),
        W::I64Eq,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::LocalSet(FOUND),
        W::Br(3),
        W::End,
        W::LocalGet(TTL),
        W::I64Const(0),
        W::I64GeS,
        W::If(BlockType::Empty),
        W::Call(now),
    ]);
    code.extend(get(entry, CACHE_TIME, ENTRY));
    code.extend([
        W::LocalTee(TIME),
        W::I64Sub,
        W::LocalGet(TTL),
        W::I64GeS,
        W::If(BlockType::Empty),
        W::LocalGet(FOUND),
        W::RefIsNull,
        W::BrIf(4),
    ]);
    code.extend(get(entry, CACHE_FORMAT, ENTRY));
    code.extend([W::LocalSet(FORMAT), W::Block(BlockType::Empty)]);
    exceptions::open_catch(code);
    if controlled {
        code.push(W::LocalGet(0));
    } else {
        let class = linker.builtin_instance(CONTROL);
        code.extend([
            W::Call(linker.initialize(class)),
            W::GlobalGet(linker.object_constant(CONTROL, "FORMAT_DEFAULT").index),
            W::I32Const(0),
            W::StructNew(class),
        ]);
    }
    code.extend([
        W::LocalGet(BASE_NAME_ARG),
        W::LocalGet(LOCALE_ARG),
        W::LocalGet(FORMAT),
        W::LocalGet(LOADER),
        W::LocalGet(FOUND),
        W::LocalGet(TIME),
        W::Call(check),
        W::LocalSet(RELOAD),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.push(W::LocalSet(CAUGHT));
    remember_failure(false, linker, code);
    code.extend([
        W::End,
        W::LocalGet(RELOAD),
        W::I32Eqz,
        W::BrIf(5),
        W::RefNull(NULL_REF),
        W::LocalSet(FOUND),
        W::Br(4),
        W::End,
        W::End,
    ]);
    Ok(())
}

// Only named modules and the application loader can use the prelinked
// catalogue. An overriding ClassLoader may resolve names differently.
// A concealed platform class contributes a cause on the first miss only.
// Run this after archive lookup, inside the normal candidate cache boundary.
fn platform_failure<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    let caller = linker.classes.load_builtin(BUNDLE);
    let failure = linker.classes.load_builtin(FAILURE);
    let (ty, init) = constructor(
        caller,
        Builtin::IllegalAccessException,
        "(Ljava/lang/String;)V",
        linker,
    )?;
    code.extend(get(failure, 0, STATE));
    code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend(standard::text(BASE, string, chars));
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(Import::BundleAccessError)),
        W::LocalTee(STREAM),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(STATE),
        cast(failure),
        W::StructNewDefault(ty),
        W::LocalTee(CAUGHT),
        W::LocalGet(STREAM),
        cast(chars),
        W::StructNew(string),
        W::Call(init),
        W::LocalGet(CAUGHT),
        set(failure, 0),
        W::End,
        W::End,
    ]);
    Ok(())
}

fn indexed<R: Read + Seek>(
    scope: Scope,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if let Scope::Module { target, caller } = scope {
        providers::search(target, caller, linker, code)?;
    }
    let entries = linker.bundle_entries(scope)?;
    for properties in [false, true] {
        for name in [BASE, ALTERNATE] {
            if name == ALTERNATE {
                code.extend([
                    W::LocalGet(name),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
            }
            for item in entries
                .iter()
                .filter(|item| matches!(item.source, Source::Properties(_)) == properties)
            {
                if properties && item.name.contains("://") {
                    continue;
                }
                let literal = linker
                    .string_literal(&item.name.encode_utf16().collect::<Vec<_>>())
                    .1;
                code.extend([
                    W::LocalGet(name),
                    W::Call(literal),
                    W::Call(linker.string_equals()),
                    W::If(BlockType::Empty),
                ]);
                exceptions::open_catch(code);
                code.extend([
                    W::Call(linker.bundle_factory(item.source)),
                    W::LocalSet(FOUND),
                    W::Br(if name == ALTERNATE { 4 } else { 3 }),
                ]);
                exceptions::close_catch(code);
                code.push(W::LocalSet(CAUGHT));
                remember_failure(false, linker, code);
                code.push(W::End);
            }
            if name == ALTERNATE {
                code.push(W::End);
            }
        }
    }
    if scope == Scope::Archive && linker.classes.target_release() >= 9 {
        platform_failure(linker, code)?;
    }
    Ok(())
}
