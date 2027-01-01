//! JSP defaults live in the Wasm instance. Only a web deployment installs
//! an engine automatically. Explicitly clearing the factory must persist.
use super::{
    Class::*,
    emit::{cast, get, set},
};
use crate::wasm::bytecode::{
    Value, collections,
    concat::word,
    documents::{nonnull, throw, virtual_call},
    exceptions::{Builtin, PAYLOAD},
    link::Linker,
};
use anyhow::Result;
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, Instruction as W, ValType};

const PAGE: Builtin = Builtin::Servlet(PageContext);
const CONTEXT: Builtin = Builtin::Servlet(Context);
const APP: Builtin = Builtin::Servlet(PageApplication);
const KEY: &str = "unjw.internal.PageApplication";
const GET: &str = "(Ljava/lang/String;)Ljava/lang/Object;";
const LIST: Builtin = Builtin::Collections(collections::Class::ArrayList);
const COMPOSITE: Builtin = Builtin::Servlet(ElCompositeResolver);

pub(super) fn emit<R: Read + Seek>(
    class: u32,
    name: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    match name {
        "getDefaultFactory" | "setDefaultFactory" => {
            let (factory, initialized) = match l.jsp_factory {
                Some(pair) => pair,
                None => {
                    let pair = (
                        l.builtin_global(
                            "jakarta/servlet/jsp/JspFactory/default",
                            Value::Ref(class),
                        ),
                        l.builtin_global("jakarta/servlet/jsp/JspFactory/initialized", Value::Int),
                    );
                    l.jsp_factory = Some(pair);
                    pair
                }
            };
            if name == "setDefaultFactory" {
                l.publish_shared_object(0, c);
                c.extend([
                    W::LocalGet(0),
                    W::GlobalSet(factory),
                    W::I32Const(1),
                    W::GlobalSet(initialized),
                ]);
            } else {
                if l.servlet_deployment().is_some() {
                    let engine = l.builtin_instance(Builtin::Servlet(PageFactory));
                    c.extend([
                        W::GlobalGet(initialized),
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::StructNewDefault(engine),
                        W::GlobalSet(factory),
                        W::I32Const(1),
                        W::GlobalSet(initialized),
                        W::End,
                    ]);
                }
                c.push(W::GlobalGet(factory));
            }
        }
        "getEngineInfo" => c.push(W::StructNewDefault(
            l.builtin_instance(Builtin::Servlet(PageEngineInfo)),
        )),
        "getSpecificationVersion" => c.push(W::Call(word("4.0", l))),
        "getPageContext" => {
            let page = l.builtin_instance(Builtin::Servlet(TagContext));
            c.extend([W::StructNewDefault(page), W::LocalTee(8)]);
            c.extend((1..=7).map(W::LocalGet));
            c.push(W::Call(virtual_call(PAGE, "initialize", "(Ljakarta/servlet/Servlet;Ljakarta/servlet/ServletRequest;Ljakarta/servlet/ServletResponse;Ljava/lang/String;ZIZ)V", l)?));
            c.push(W::LocalGet(8));
            return Ok(vec![PAYLOAD]);
        }
        "releasePageContext" => c.extend([
            W::LocalGet(1),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::Call(virtual_call(PAGE, "release", "()V", l)?),
            W::End,
        ]),
        "getJspApplicationContext" => {
            nonnull(1, l, c);
            let key = word(KEY, l);
            let app = l.builtin_instance(APP);
            c.extend([
                W::LocalGet(1),
                W::Call(key),
                W::Call(virtual_call(CONTEXT, "getAttribute", GET, l)?),
                W::LocalTee(2),
                W::RefIsNull,
                W::If(BlockType::Empty),
                W::LocalGet(1),
                W::Call(key),
                W::StructNewDefault(app),
                W::LocalTee(2),
                W::Call(virtual_call(
                    CONTEXT,
                    "setAttribute",
                    "(Ljava/lang/String;Ljava/lang/Object;)V",
                    l,
                )?),
                W::End,
                W::LocalGet(2),
            ]);
            return Ok(vec![PAYLOAD]);
        }
        "getExpressionFactory" if l.classes.declares_el_provider() => {
            // Keep the selected instance on this application, just like the
            // builtin. A failed discovery leaves the slot empty for retry.
            c.extend(get(class, 3, 0));
            c.extend([
                W::RefIsNull,
                W::If(BlockType::Empty),
                W::LocalGet(0),
                cast(class),
                W::Call(crate::wasm::bytecode::instant::static_call(
                    class,
                    Builtin::Servlet(ElFactory),
                    "newInstance",
                    "()Ljakarta/el/ExpressionFactory;",
                    l,
                )?),
                set(class, 3),
                W::End,
            ]);
            c.extend(get(class, 3, 0));
        }
        "getExpressionFactory" => {
            super::el::lazy_field(class, 3, Builtin::Servlet(ElFactoryImpl), l, c)?;
        }
        "addELResolver" => {
            nonnull(1, l, c);
            c.extend(get(class, 2, 0));
            c.push(W::If(BlockType::Empty));
            throw(Builtin::IllegalStateException, l, c);
            c.push(W::End);
            super::el::lazy_field(class, 0, COMPOSITE, l, c)?;
            c.extend([
                W::LocalGet(1),
                W::Call(virtual_call(
                    COMPOSITE,
                    "add",
                    "(Ljakarta/el/ELResolver;)V",
                    l,
                )?),
            ]);
        }
        "addELContextListener" => {
            nonnull(1, l, c);
            super::el::lazy_field(class, 1, LIST, l, c)?;
            c.extend([
                W::LocalGet(1),
                W::Call(virtual_call(LIST, "add", "(Ljava/lang/Object;)Z", l)?),
                W::Drop,
            ]);
        }
        _ => unreachable!(),
    }
    Ok(vec![])
}

// PageEl.context local 2 holds the composite resolver.
pub(super) fn connect<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    let app = l.builtin_instance(APP);
    c.extend([
        W::LocalGet(0),
        W::Call(virtual_call(
            PAGE,
            "getServletContext",
            "()Ljakarta/servlet/ServletContext;",
            l,
        )?),
        W::LocalTee(4),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(4),
        W::Call(word(KEY, l)),
        W::Call(virtual_call(CONTEXT, "getAttribute", GET, l)?),
        W::LocalTee(4),
    ]);
    l.type_test(app, c);
    c.extend([
        W::If(BlockType::Empty),
        W::LocalGet(4),
        cast(app),
        W::I32Const(1),
        set(app, 2),
    ]);
    c.extend(get(app, 0, 4));
    c.extend([
        W::LocalTee(5),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(2),
        W::LocalGet(5),
        W::Call(virtual_call(
            COMPOSITE,
            "add",
            "(Ljakarta/el/ELResolver;)V",
            l,
        )?),
        W::End,
    ]);
    c.extend([W::End, W::End]);
    Ok(())
}

// The page caches the ELContext before notification, so a listener may
// obtain it again without triggering recursive creation.
pub(super) fn notify<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let app = l.builtin_instance(APP);
    let (event, init) = collections::constructor(
        class,
        Builtin::Servlet(ElContextEvent),
        "(Ljakarta/el/ELContext;)V",
        l,
    )?;
    c.push(W::LocalGet(4));
    l.type_test(app, c);
    c.push(W::If(BlockType::Empty));
    c.extend(get(app, 1, 4));
    c.extend([
        W::LocalTee(5),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::StructNewDefault(event),
        W::LocalTee(6),
        W::LocalGet(1),
        W::Call(init),
        W::LocalGet(5),
        W::Call(virtual_call(LIST, "size", "()I", l)?),
        W::LocalSet(8),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(7),
        W::LocalGet(8),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(5),
        W::LocalGet(7),
        W::Call(virtual_call(LIST, "get", "(I)Ljava/lang/Object;", l)?),
        W::LocalGet(6),
        W::Call(virtual_call(
            Builtin::Servlet(ElContextListener),
            "contextCreated",
            "(Ljakarta/el/ELContextEvent;)V",
            l,
        )?),
        W::LocalGet(7),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(7),
        W::Br(0),
        W::End,
        W::End,
        W::End,
        W::End,
    ]);
    Ok(())
}
