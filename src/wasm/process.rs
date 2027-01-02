//! Java shutdown and subprocess entry points for WASI guests.

use wasm_encoder::{
    ComponentBuilder, ComponentExportKind, ComponentTypeRef, InstanceType, PrimitiveValType,
};

pub(super) const MODULE: &str = "unjw:runtime/process";
pub(super) const EXIT: &str = "exit";

pub(super) fn component_import(builder: &mut ComponentBuilder) -> u32 {
    const EXIT_WITH_CODE: &str = "exit-with-code";
    let mut exit = InstanceType::new();
    exit.ty()
        .function()
        .params([("status-code", PrimitiveValType::U8)])
        .result(None);
    exit.export(EXIT_WITH_CODE, ComponentTypeRef::Func(0));
    let ty = builder.type_instance(None, &exit);
    let instance = builder.import("wasi:cli/exit@0.2.12", ComponentTypeRef::Instance(ty));
    let function = builder.alias_export(instance, EXIT_WITH_CODE, ComponentExportKind::Func);
    builder.lower_func(None, function, [])
}
