//! Default behavior inherited by archive-defined locale service providers.
use super::*;
use crate::wasm::bytecode::services::shared::providers;

pub(super) fn supports_locale<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let locale = Builtin::Collections(super::super::collections::Class::Locale);
    let strip = virtual_call(locale, "stripExtensions", LOCALE, linker)?;
    let equals = virtual_call(locale, "equals", "(Ljava/lang/Object;)Z", linker)?;
    let available = virtual_call(
        LocaleServiceProvider.builtin(),
        "getAvailableLocales",
        "()[Ljava/util/Locale;",
        linker,
    )?;
    let array = linker.classes.load("[Ljava/util/Locale;")?;
    nonnull(1, linker, code);
    code.extend([
        W::LocalGet(1),
        W::Call(strip),
        W::LocalSet(1),
        W::LocalGet(0),
        W::Call(available),
        W::LocalSet(2),
    ]);
    nonnull(2, linker, code);
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(3),
        W::LocalGet(2),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(1),
        W::LocalGet(2),
        cast(array),
        W::LocalGet(3),
        W::ArrayGet(array),
        W::Call(strip),
        W::Call(equals),
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Return,
        W::End,
        W::LocalGet(3),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(3),
        W::Br(0),
        W::End,
        W::End,
        W::I32Const(0),
    ]);
    Ok(vec![PAYLOAD, ValType::I32])
}

pub(super) fn compact_error<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let get_class = virtual_call(Builtin::Object, "getClass", "()Ljava/lang/Class;", linker)?;
    let name = virtual_call(Builtin::Class, "getName", STRING, linker)?;
    code.extend([
        W::Call(concat::word("The ", linker)),
        W::LocalGet(0),
        W::Call(get_class),
        W::Call(name),
        W::Call(concat::word(
            " should override this method to return compact number format instance of ",
            linker,
        )),
    ]);
    concat::object_string(1, linker, code)?;
    code.push(W::Call(concat::word(" locale and ", linker)));
    concat::object_string(2, linker, code)?;
    code.extend([
        W::Call(concat::word(" style.", linker)),
        W::Call(linker.concatenate_strings(7)),
        W::LocalSet(3),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::UnsupportedOperationException),
        W::LocalGet(3),
        code,
    );
    Ok(vec![PAYLOAD])
}

// Only archives declaring the corresponding service need the ServiceLoader path.
// Preserve the normal factory body for absent providers and unsupported locales.
pub(super) fn dispatch<R: Read + Seek>(
    method: Method,
    class: u32,
    linker: &mut Linker<R>,
    locals: &mut Vec<ValType>,
    body: &mut Vec<W<'static>>,
    start: usize,
) -> Result<()> {
    use crate::wasm::{
        archive_runtime::{break_iterator as breaks, decimal_format as decimal},
        bytecode::{collections, instant::static_call},
    };
    use date_format::Style;
    if linker.classes.target_release() == 8 {
        // Java 8 looks for installed providers outside the application class path.
        return Ok(());
    }
    let mut styles = Vec::new();
    let mut style_count = 0;
    let mut compact = false;
    let (provider, name, explicit) = match method {
        Method::Boundary(boundaries::Method::Factory(kind, explicit)) => {
            let name = match kind {
                breaks::WORD => "getWordInstance",
                breaks::LINE => "getLineInstance",
                breaks::SENTENCE => "getSentenceInstance",
                _ => "getCharacterInstance",
            };
            (BreakIteratorProvider, name, explicit)
        }
        Method::Collator(collator::Method::Factory(explicit)) => {
            (CollatorProvider, "getInstance", explicit)
        }
        Method::DateSymbols(date_symbols::Method::Factory(explicit)) => {
            (DateFormatSymbolsProvider, "getInstance", explicit)
        }
        Method::DecimalSymbols(decimal_symbols::Method::Factory(explicit)) => {
            (DecimalFormatSymbolsProvider, "getInstance", explicit)
        }
        Method::Date(date_format::Method::Factory(style, args, explicit)) => {
            let (name, count) = match style {
                Style::Time => ("getTimeInstance", 1),
                Style::Date => ("getDateInstance", 1),
                Style::Both | Style::Short => ("getDateTimeInstance", 2),
            };
            style_count = args;
            for i in 0..count {
                styles.push(if args > 0 {
                    W::LocalGet(i)
                } else {
                    W::I32Const(if matches!(style, Style::Short) { 3 } else { 2 })
                });
            }
            (DateFormatProvider, name, explicit)
        }
        Method::Decimal(decimal_format::Method::Factory(kind, explicit)) => {
            let name = match kind {
                decimal::INTEGER => "getIntegerInstance",
                decimal::CURRENCY => "getCurrencyInstance",
                decimal::PERCENT_STYLE => "getPercentInstance",
                _ => "getNumberInstance",
            };
            (NumberFormatProvider, name, explicit)
        }
        Method::Decimal(decimal_format::Method::Compact(explicit)) => {
            compact = true;
            (NumberFormatProvider, "getCompactNumberInstance", explicit)
        }
        _ => return Ok(()),
    };
    let service = provider.builtin();
    let Some(slot) = declared(provider, linker) else {
        return Ok(());
    };
    let desc = Method::operation_signatures(provider)
        .find(|(method, _)| *method == name)
        .expect("text provider method")
        .1;
    let locale =
        locals.len() as u32 + style_count + u32::from(explicit) + u32::from(explicit && compact);
    let list = locale + 1;
    let current = list + 1;
    let candidates = current + 1;
    let index = candidates + 1;
    let position = index + 1;
    locals.extend([PAYLOAD; 4]);
    locals.extend([ValType::I32; 2]);
    let mut code = vec![
        W::Block(BlockType::Empty),
        W::Call(linker.import(Import::TextSpiEnabled)),
        W::I32Eqz,
        W::BrIf(0),
    ];
    // Invalid styles go through the regular DateFormat diagnostics.
    for i in 0..style_count {
        code.extend([W::LocalGet(i), W::I32Const(3), W::I32GtU, W::BrIf(0)]);
    }
    if explicit {
        nonnull(style_count, linker, &mut code);
        if compact {
            nonnull(1, linker, &mut code);
        }
        code.push(W::LocalGet(style_count));
    } else if matches!(provider, CollatorProvider | BreakIteratorProvider) {
        code.push(W::Call(static_call(
            class,
            Builtin::Collections(collections::Class::Locale),
            "getDefault",
            LOCALE,
            linker,
        )?));
    } else {
        code.push(W::Call(linker.format_locale()));
    }
    code.push(W::LocalSet(locale));
    let array = linker.classes.load("[Ljava/util/Locale;")?;
    let locale_ty = linker
        .classes
        .load_builtin(Builtin::Collections(collections::Class::Locale));
    let chars = linker.classes.load("[C")?;
    code.extend([
        W::LocalGet(locale),
        cast(locale_ty),
        W::StructNewDefault(linker.runtime_string()),
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::I32Const(0),
        W::ArrayNewDefault(array),
        W::I32Const(i32::from(linker.classes.target_release())),
        W::I32Const(i32::from(!matches!(
            provider,
            CollatorProvider | BreakIteratorProvider
        ))),
        W::Call(linker.import(Import::TextSpiCandidates)),
        W::LocalSet(candidates),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(candidates),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
    ]);
    providers(slot, list, position, current, linker, &mut code)?;
    code.extend([
        W::LocalGet(current),
        W::LocalGet(candidates),
        cast(array),
        W::LocalGet(index),
        W::ArrayGet(array),
        W::Call(virtual_call(
            LocaleServiceProvider.builtin(),
            "isSupportedLocale",
            "(Ljava/util/Locale;)Z",
            linker,
        )?),
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(current),
    ]);
    code.extend(styles);
    code.push(W::LocalGet(locale));
    if compact {
        if explicit {
            code.push(W::LocalGet(1));
        } else {
            let style = NumberStyle.builtin();
            let ty = linker.classes.load_builtin(style);
            code.extend([
                W::Call(linker.initialize(ty)),
                W::GlobalGet(linker.object_constant(style, "SHORT").index),
            ]);
        }
    }
    code.extend([
        W::Call(virtual_call(service, name, desc, linker)?),
        W::LocalTee(current),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(current),
        W::Return,
        W::End,
        W::End,
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
    ]);
    body.splice(start..start, code);
    Ok(())
}

// Same order as dynamic_class::SHARED_PROVIDER_EXPORTS.
pub(in crate::wasm::bytecode) const PROVIDERS: [Class; 6] = [
    BreakIteratorProvider,
    CollatorProvider,
    DateFormatProvider,
    DateFormatSymbolsProvider,
    DecimalFormatSymbolsProvider,
    NumberFormatProvider,
];

fn declared<R: Read + Seek>(service: Class, linker: &Linker<R>) -> Option<u8> {
    let index = PROVIDERS.iter().position(|&p| p == service)? as u8;
    (linker.archive_shared_providers & (1 << index) != 0
        || linker.classes.declares_service(service.builtin()))
    .then_some(index)
}

pub(in crate::wasm::bytecode) fn available<R: Read + Seek>(
    owner: Option<Class>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use crate::wasm::bytecode::collections;
    let import = match owner {
        Some(BreakIteratorProvider) => Import::BreakLocales,
        Some(CollatorProvider) => Import::CollatorLocales,
        None => Import::AvailableLocales,
        _ => Import::TextFormatLocales,
    };
    locales_array(import, linker, code)?;
    let declared: Vec<_> = PROVIDERS
        .into_iter()
        .filter(|&p| owner.is_none_or(|o| p == o))
        .filter_map(|p| declared(p, linker))
        .collect();
    if linker.classes.target_release() == 8 || declared.is_empty() {
        return Ok(vec![]);
    }
    let (result, list, current, position) = (0, 1, 2, 3);
    let array = linker.classes.load("[Ljava/util/Locale;")?;
    let chars = linker.classes.load("[C")?;
    let locale = linker.builtin_instance(Builtin::Collections(collections::Class::Locale));
    let get = virtual_call(
        LocaleServiceProvider.builtin(),
        "getAvailableLocales",
        "()[Ljava/util/Locale;",
        linker,
    )?;
    code.extend([
        W::LocalSet(result),
        W::Call(linker.import(Import::TextSpiEnabled)),
        W::If(BlockType::Empty),
    ]);
    for provider in declared {
        providers(provider, list, position, current, linker, code)?;
        code.extend([
            W::LocalGet(result),
            cast(array),
            W::LocalGet(current),
            W::Call(get),
            cast(array),
            W::StructNewDefault(locale),
            W::StructNewDefault(linker.runtime_string()),
            W::I32Const(0),
            W::ArrayNewDefault(chars),
            W::Call(linker.import(Import::TextSpiMerge)),
            W::LocalSet(result),
            W::Br(0),
            W::End,
            W::End,
        ]);
    }
    code.extend([W::End, W::LocalGet(result)]);
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}
