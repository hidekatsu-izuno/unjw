//! -Xlint:auxiliaryclass warns when source lookup by the declared type name
//! would not locate the compilation unit defining that top-level type.

use super::{Resolver, Span, TypeOrigin, enter};

pub(in crate::java::compiler::emit) fn collect(
    sources: &[enter::Source<'_>],
    declarations: &enter::Declarations<'_>,
    resolver: &Resolver<'_, '_>,
) -> Vec<(usize, Span)> {
    if sources.len() < 2 {
        return Vec::new();
    }
    let mut auxiliary = Vec::new();
    for (source, entered) in sources.iter().zip(declarations.sources()) {
        let file = source.file_name.rsplit(['/', '\\']).next().unwrap();
        for &id in &entered.top_level_types {
            let ty = declarations.ty(id);
            if matches!(ty.origin, TypeOrigin::Explicit(_))
                && file.strip_suffix(".java") != Some(ty.simple_name.as_str())
            {
                auxiliary.push(id);
            }
        }
    }
    let mut warnings = Vec::new();
    if !auxiliary.is_empty() {
        super::collect_types(declarations, resolver, "auxiliaryclass", &mut warnings, &auxiliary);
    }
    warnings
}

#[cfg(test)]
mod tests {
    use crate::java::{
        JavaVersion,
        compiler::{
            classpath::ClassPath,
            emit::{Options, ParsedSources, SourceFile},
        },
    };

    #[test]
    fn auxiliary_class_warning_requires_a_different_source_file() {
        let version = JavaVersion::Java25;
        let mut parsed = ParsedSources::new(version, version, Options {
            compiler_release: version,
            parameter_names: false,
            source_file: true,
        }).unwrap();
        let texts = [
            "package p; class Use { Local own; Holder.Inner nested; Extra foreign;\n\
             @SuppressWarnings(\"auxiliaryclass\") Extra hidden; } class Local { Local self; }",
            "package p; public class Holder { public static class Inner {} } class Extra {}",
        ];
        let units = texts.map(|text| text.encode_utf16().collect::<Vec<_>>());
        let files = [
            SourceFile { file_name: "Use.java", text: &units[0] },
            SourceFile { file_name: "Holder.java", text: &units[1] },
        ];
        parsed.enable_auxiliary_class_warnings();
        parsed.compile(&files, &ClassPath::with_platform(version), &[]).unwrap();
        let warnings = parsed.auxiliary_class_uses();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].0, 0);
        assert_eq!(warnings[0].1.start, texts[0].find("Extra foreign").unwrap());
    }
}
