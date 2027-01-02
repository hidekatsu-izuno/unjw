//! Generate an ordered patch that transforms one JSON structure into another.

pub(super) mod retained;

use std::sync::Arc;

use indexmap::IndexMap;
use unjw::wasm::archive_runtime::document as doc;
use sonic_rs::Value;

use super::super::{Json, comparison};

enum Step {
    Compare(String, Json, Json),
    Emit(&'static str, String, Option<Json>),
}

pub(super) fn generate(source: &Json, target: &Json) -> Json {
    let mut operations = Vec::new();
    let mut pending = vec![Step::Compare(String::new(), source.clone(), target.clone())];
    while let Some(step) = pending.pop() {
        match step {
            Step::Emit(op, path, value) => operations.push(operation(op, &path, value)),
            Step::Compare(path, before, after) => match (before.kind(), after.kind()) {
                (doc::OBJECT, doc::OBJECT) => {
                    pending.extend(object(&path, &before, &after).into_iter().rev())
                }
                (doc::ARRAY, doc::ARRAY) => {
                    pending.extend(array(&path, &before, &after).into_iter().rev())
                }
                _ if !comparison::equal(&before, &after, false) => {
                    operations.push(operation("replace", &path, Some(after)))
                }
                _ => {}
            },
        }
    }
    Json::Array(Arc::new(operations))
}

fn operation(op: &str, path: &str, value: Option<Json>) -> Json {
    let mut fields = IndexMap::new();
    for (name, text) in [("op", op), ("path", path)] {
        fields.insert(name.into(), Json::Parsed(Value::from(text)));
    }
    if let Some(value) = value {
        fields.insert("value".into(), value);
    }
    Json::Object(Arc::new(fields))
}

fn member(path: &str, name: &str) -> String {
    format!("{path}/{}", name.replace('~', "~0").replace('/', "~1"))
}

fn object(path: &str, source: &Json, target: &Json) -> Vec<Step> {
    let source = source.object_members();
    let target = target.object_members();
    let mut steps = Vec::new();
    for (name, before) in &source {
        let path = member(path, name);
        steps.push(match target.get(name) {
            Some(after) => Step::Compare(path, before.clone(), after.clone()),
            None => Step::Emit("remove", path, None),
        });
    }
    for (name, after) in target {
        if !source.contains_key(&name) {
            steps.push(Step::Emit("add", member(path, &name), Some(after)));
        }
    }
    steps
}

fn array(path: &str, source: &Json, target: &Json) -> Vec<Step> {
    let before = source.size();
    let after = target.size();
    let shortest = before.min(after);
    let equal = |left, right| {
        comparison::equal(
            &source.item(left).unwrap(),
            &target.item(right).unwrap(),
            false,
        )
    };
    let prefix = (0..shortest)
        .take_while(|&index| equal(index, index))
        .count();
    let suffix = (0..shortest - prefix)
        .take_while(|&from_end| equal(before - from_end - 1, after - from_end - 1))
        .count();
    let (before, after) = (before - suffix, after - suffix);
    let mut steps = Vec::new();
    for index in prefix..before.min(after) {
        steps.push(Step::Compare(
            format!("{path}/{index}"),
            source.item(index).unwrap(),
            target.item(index).unwrap(),
        ));
    }
    for index in (after..before).rev() {
        steps.push(Step::Emit("remove", format!("{path}/{index}"), None));
    }
    for index in before..after {
        steps.push(Step::Emit(
            "add",
            format!("{path}/{index}"),
            target.item(index),
        ));
    }
    steps
}
