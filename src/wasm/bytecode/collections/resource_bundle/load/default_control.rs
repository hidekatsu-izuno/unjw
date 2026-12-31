//! Service selection for classpath ResourceBundle.getBundle overloads.
use super::*;
use crate::wasm::bytecode::services;

pub(super) fn select<R: Read + Seek>(linker: &mut Linker<R>) -> Result<(Signature, Body)> {
    const LIST: u32 = 1;
    const CURRENT: u32 = 2;
    const POSITION: u32 = 3;
    let service = Builtin::Collections(BundleControlProvider);
    let select = virtual_call(
        service,
        "getControl",
        "(Ljava/lang/String;)Ljava/util/ResourceBundle$Control;",
        linker,
    )?;
    let mut code = Vec::new();
    services::shared::providers(
        services::shared::BUNDLE_CONTROL,
        LIST,
        POSITION,
        CURRENT,
        linker,
        &mut code,
    )?;
    code.extend([
        W::LocalGet(CURRENT),
        W::LocalGet(BASE),
        W::Call(select),
        W::LocalTee(CURRENT),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(CURRENT),
        W::Return,
        W::End,
        W::End,
        W::RefNull(NULL_REF),
        W::End,
    ]);
    Ok((
        Signature {
            params: vec![Value::Ref(linker.runtime_string())],
            result: Some(Value::Ref(
                linker
                    .classes
                    .load_builtin(Builtin::Collections(BundleControl)),
            )),
        },
        Body::new([PAYLOAD, PAYLOAD, wasm_encoder::ValType::I32], code),
    ))
}
