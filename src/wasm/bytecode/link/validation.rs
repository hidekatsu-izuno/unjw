//! Report which linked operation produced an invalid Wasm body.

use crate::wasm::bytecode::body::FunctionTarget;

use super::{Classes, Result, Task};
use crate::java::classfile::MethodRef;
use wasmparser::{Parser, Payload, Validator, WasmFeatures};

pub(super) fn module<R>(
    bytes: &[u8],
    features: WasmFeatures,
    imports: u32,
    targets: &[FunctionTarget],
    tasks: &[Task],
    classes: &Classes<R>,
) -> Result<()> {
    Validator::new_with_features(features)
        .validate_all(bytes)
        .map(drop)
        .map_err(|error| {
            let context = context(bytes, error.offset(), imports, targets, tasks, classes);
            anyhow::Error::new(error).context(context)
        })
}

fn context<R>(
    bytes: &[u8],
    offset: u64,
    imports: u32,
    targets: &[FunctionTarget],
    tasks: &[Task],
    classes: &Classes<R>,
) -> String {
    let label = "invalid generated WebAssembly";
    let bodies = Parser::new(0)
        .parse_all(bytes)
        .filter_map(|section| match section {
            Ok(Payload::CodeSectionEntry(body)) => Some(body),
            _ => None,
        });
    let Some((ordinal, body)) = bodies
        .enumerate()
        .find(|(_, body)| body.range().contains(&offset))
    else {
        return label.into();
    };

    let index = imports + ordinal as u32;
    let describe = |index| {
        let task = targets
            .iter()
            .zip(tasks)
            .find(|(target, _)| target.index == index && target.arm.is_none())
            .map(|(_, task)| task);
        task.and_then(|task| describe_task(task, classes))
    };
    let mut detail = format!("{label} in function {index}");
    if let Some(owner) = describe(index) {
        detail.push_str(&format!(" ({owner})"));
    }
    if let Some((operation, _)) = body.get_operators_reader().ok().and_then(|reader| {
        reader
            .into_iter_with_offsets()
            .map_while(|operation| operation.ok())
            .take_while(|(_, position)| *position <= offset)
            .last()
    }) {
        detail.push_str(&format!(" at {operation:?}"));
        if let wasmparser::Operator::StructSet {
            struct_type_index, ..
        } = operation
            && struct_type_index < classes.count()
        {
            detail.push_str(&format!(" ({})", classes.name(struct_type_index)));
        }
        if let wasmparser::Operator::Call { function_index } = operation
            && let Some(callee) = describe(function_index)
        {
            detail.push_str(&format!(" ({callee})"));
        }
    }
    // Keep the last few producers visible even for synthetic helpers that
    // have no Java method name. Avoid emitting string or data contents.
    if let Ok(reader) = body.get_operators_reader() {
        let mut recent = std::collections::VecDeque::new();
        for (operation, _) in reader
            .into_iter_with_offsets()
            .map_while(|op| op.ok())
            .take_while(|(_, position)| *position < offset)
        {
            if recent.len() == 10 {
                recent.pop_front();
            }
            recent.push_back(operation);
        }
        detail.push_str(&format!(" after {recent:?}"));
    }
    detail
}

fn method_name(method: &MethodRef) -> String {
    format!("{}.{}{}", method.class, method.name, method.descriptor)
}

fn describe_task<R>(task: &Task, classes: &Classes<R>) -> Option<String> {
    match task {
        Task::Method(method)
        | Task::ScopedReflectLookup(method)
        | Task::ArrayMethod(method, _)
        | Task::InternalMethod(method, _)
        | Task::MonitorBody(method)
        | Task::VarHandleAccess(method)
        | Task::ProxyInvoke(_, _, method) => Some(method_name(method)),
        Task::HandleDispatch => Some("method handle dispatch".into()),
        Task::Import(import) => Some(import.name().into()),
        Task::ReflectHelper(_) => Some("reflection helper".into()),
        Task::Virtual(call) => Some(format!("dispatch for {}", method_name(&call.method))),
        Task::Initialize(class) => Some(format!("{}.<clinit>", classes.name(*class))),
        _ => None,
    }
}
