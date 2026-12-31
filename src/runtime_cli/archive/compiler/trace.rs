//! Optional javac debugging output uses the same filesystem as class output.
use super::{Failure, Runtime, SourceFile, file_manager::join, write_compiler_output};
use std::fmt::Write;
use unjw::java::compiler::emit::trace::{Options, Report};

#[derive(Default)]
pub(super) struct Settings<'a> {
    graphs: Option<&'a str>,
    completion: Option<&'a str>,
    lambdas: bool,
}

impl<'a> Settings<'a> {
    pub(super) fn parse(&mut self, arg: &'a str) -> Result<(), Failure> {
        match arg.split_once('=').unwrap_or((arg, "")) {
            ("dumpInferenceGraphsTo", path) if !path.is_empty() => self.graphs = Some(path),
            ("dumpLambdaToMethodStats", "") => self.lambdas = true,
            ("completionDeps", modes) => self.completion = Some(modes),
            _ => return Err(Failure::usage(format!("invalid --debug option: {arg}"))),
        }
        Ok(())
    }

    pub(super) fn options(&self) -> Option<Options> {
        let options = Options {
            inference: self.graphs.is_some(),
            completions: self.completion.is_some(),
            lambdas: self.lambdas,
        };
        (options.inference || options.completions || options.lambdas).then_some(options)
    }

    pub(super) fn write(
        &self,
        runtime: &Runtime,
        release: i32,
        files: &[SourceFile<'_>],
        report: Report,
    ) -> anyhow::Result<()> {
        let save = |path: &str, graph: String| {
            write_compiler_output(runtime, path, release, graph.into_bytes())
                .map_err(|error| anyhow::anyhow!("cannot write {path}: {error:?}"))
        };
        if let Some(modes) = self.completion
            && let Some(file) = modes.split(',').find_map(|m| m.strip_prefix("file="))
        {
            save(file, dependencies(&report, modes))?;
        }
        if let Some(path) = self.graphs {
            for (name, graph) in report.graphs {
                save(&join(path, &name), graph)?;
            }
        }
        for ((source, start), message) in report.notes {
            let file = &files[source];
            let line = 1 + file.text[..start].iter().filter(|&&b| b == 10).count();
            let begin = file.text[..start]
                .iter()
                .rposition(|&b| b == 10)
                .map_or(0, |p| p + 1);
            let end = file.text[start..]
                .iter()
                .position(|&b| b == 10 || b == 13)
                .map_or(file.text.len(), |p| start + p);
            let text = String::from_utf16_lossy(&file.text[begin..end]);
            let (title, details) = message.split_once('\n').unwrap_or((&message, ""));
            eprintln!(
                "{}:{line}: Note: {title}\n{text}\n{}^\n{details}",
                file.file_name,
                " ".repeat(start - begin)
            );
        }
        Ok(())
    }
}

fn dependencies(report: &Report, modes: &str) -> String {
    let modes: Vec<_> = modes.split(',').collect();
    let enabled = |mode: &str| {
        modes.contains(&mode)
            || (modes.contains(&"all") && !modes.iter().any(|v| v.strip_prefix('-') == Some(mode)))
    };
    let mut graph = String::from("digraph CompletionDeps {\n");
    let selected = |name: &str| {
        enabled(if report.sources.contains(name) {
            "source"
        } else {
            "class"
        })
    };
    for (owner, refs) in &report.dependencies {
        if !selected(owner) {
            continue;
        }
        let shape = if report.sources.contains(owner) {
            "box"
        } else {
            "ellipse"
        };
        writeln!(graph, "{owner:?} [shape={shape}]").unwrap();
        for target in refs {
            if selected(target) {
                writeln!(graph, "{owner:?} -> {target:?}").unwrap();
            }
        }
    }
    graph.push_str("}\n");
    graph
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime_cli::archive::compiler::{Arguments, ClassPath, JavaVersion, emit};

    #[test]
    fn tracing_preserves_speculative_and_target_bounds() {
        let flags = [
            "--debug=dumpInferenceGraphsTo=.",
            "--debug",
            "completionDeps",
            "--debug=dumpLambdaToMethodStats",
            "Example.java",
        ]
        .map(str::to_owned);
        let version = JavaVersion::Java25;
        let args =
            Arguments::parse(version, &flags, true).unwrap_or_else(|e| panic!("{}", e.message));
        let mut parsed = emit::ParsedSources::new(version, version, args.options).unwrap();
        parsed.enable_tracing(args.trace.options().unwrap());
        let input = "import java.util.List; class Example { <Z> List<Z> make() { return null; } void run() { List<String> x = make(); Runnable f = () -> {}; Runnable g = this::run; } }";
        let text: Vec<_> = input.encode_utf16().collect();
        parsed
            .compile(
                &[SourceFile {
                    file_name: "Example.java",
                    text: &text,
                }],
                &ClassPath::with_platform(version),
                &[],
            )
            .unwrap();
        let report = parsed.take_trace().unwrap();
        let start = input.find("make();").unwrap();
        for (mode, expected) in [("CHECK", "java.lang.String"), ("SPECULATIVE", "")] {
            let file = format!("make@{start}[mode={mode},step=BASIC]_0.dot");
            let graph = &report.graphs[&file];
            assert!(graph.contains(&format!("var Z - upper bounds = java.lang.Object, lower bounds = , eq bounds = {expected}\\n")), "{graph}");
        }
        assert!(dependencies(&report, "all").contains("\"Example\" -> \"java.lang.Object\""));
        for (token, title) in [
            ("() ->", "lambda expression"),
            ("this::run", "method reference"),
        ] {
            assert!(report.notes[&(0, input.find(token).unwrap())].contains(title));
        }
    }
}
