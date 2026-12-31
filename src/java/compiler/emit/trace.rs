//! Optional compiler diagnostics. Retain bounds only while selecting a method.
use crate::java::compiler::{
    resolve::{InvocationPhase, MethodBinding, MethodId},
    signature::{Argument, Type, TypeParameter},
};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet, HashMap},
    fmt::Write,
};

#[derive(Clone, Copy, Default)]
pub struct Options {
    pub inference: bool,
    pub completions: bool,
    pub lambdas: bool,
}

#[derive(Default)]
pub struct Report {
    pub(super) options: Options,
    pub graphs: BTreeMap<String, String>,
    pub notes: BTreeMap<(usize, usize), String>,
    pub sources: BTreeSet<String>,
    pub dependencies: BTreeMap<String, BTreeSet<String>>,
}

#[derive(Default)]
pub(in crate::java::compiler) struct Inference(RefCell<HashMap<(MethodId, bool), Vec<Variable>>>);

struct Variable {
    name: String,
    bounds: String,
    dependencies: Vec<usize>,
}

fn display(ty: &Type) -> String {
    match ty {
        Type::Class {
            name, arguments, ..
        } => {
            let mut s = name.replace(['/', '$'], ".");
            if !arguments.is_empty() {
                let args = arguments
                    .iter()
                    .map(|arg| match arg {
                        Argument::Exact(t) => display(t),
                        Argument::Extends(t) => format!("? extends {}", display(t)),
                        Argument::Super(t) => format!("? super {}", display(t)),
                        Argument::Any => "?".to_owned(),
                    })
                    .collect::<Vec<_>>();
                write!(s, "<{}>", args.join(",")).unwrap();
            }
            s
        }
        Type::Variable(v) => v.clone(),
        Type::Primitive(p) => p.to_string(),
        Type::Array(t) => format!("{}[]", display(t)),
        Type::Intersection(bounds) => bounds.iter().map(display).collect::<Vec<_>>().join(" & "),
    }
}

impl Inference {
    pub(in crate::java::compiler) fn record<'a>(
        &self,
        method: MethodId,
        targeted: bool,
        vars: &[TypeParameter],
        constraints: impl Fn(usize) -> (&'a [Type], &'a [Type], &'a [Type]),
    ) {
        if vars.is_empty() {
            return;
        }
        let nodes = vars
            .iter()
            .enumerate()
            .map(|(i, var)| {
                let (upper, lower, eq) = constraints(i);
                let dependencies = vars
                    .iter()
                    .enumerate()
                    .filter_map(|(j, v)| {
                        var.bounds
                            .iter()
                            .chain(upper)
                            .chain(lower)
                            .chain(eq)
                            .any(|bound| bound.mentions_variable(&v.name))
                            .then_some(j)
                    })
                    .collect();
                let mut limits: Vec<_> = var.bounds.iter().chain(upper).map(display).collect();
                if limits.is_empty() {
                    limits.push("java.lang.Object".into());
                }
                let bounds = format!(
                    "var {} - upper bounds = {}, lower bounds = {}, eq bounds = {}\\n",
                    var.name,
                    limits.join(","),
                    lower.iter().map(display).collect::<Vec<_>>().join(","),
                    eq.iter().map(display).collect::<Vec<_>>().join(",")
                );
                Variable {
                    name: var.name.clone(),
                    bounds,
                    dependencies,
                }
            })
            .collect();
        self.0.borrow_mut().insert((method, targeted), nodes);
    }
}

impl Report {
    pub(super) fn new(options: Options) -> Self {
        Self {
            options,
            ..Self::default()
        }
    }

    pub(super) fn invocation(
        &mut self,
        inference: Inference,
        method: &MethodBinding,
        start: usize,
        targeted: bool,
    ) {
        // A target-typed invocation may perform both phases within a
        // single bind. Keep the original constraints alongside the refined set.
        let mut phases = inference.0.into_inner();
        let initial = phases.remove(&(method.method, false));
        let refined = phases.remove(&(method.method, true));
        if let Some(nodes) = &initial {
            self.write_graph(method, start, "SPECULATIVE", nodes);
        }
        if targeted && let Some(nodes) = refined.as_ref().or(initial.as_ref()) {
            self.write_graph(method, start, "CHECK", nodes);
        }
    }

    fn write_graph(&mut self, method: &MethodBinding, start: usize, mode: &str, nodes: &[Variable]) {
        let step = match method.phase {
            InvocationPhase::Strict => "BASIC",
            InvocationPhase::Loose => "BOX",
            InvocationPhase::VariableArity => "VARARITY",
        };
        let filename = format!("{}@{start}[mode={mode},step={step}]_0.dot", method.name);
        let mut graph = format!("digraph inferenceGraph{start} {{\nlabel = \"");
        for v in nodes {
            graph.push_str(&v.bounds);
        }
        graph.push_str("\";\n");
        for (i, v) in nodes.iter().enumerate() {
            writeln!(graph, "{i} [label=\"[{}]\"]", v.name).unwrap();
            for j in &v.dependencies {
                writeln!(graph, "{i} -> {j}").unwrap();
            }
        }
        graph.push_str("}\n");
        self.graphs.insert(filename, graph);
    }
}
