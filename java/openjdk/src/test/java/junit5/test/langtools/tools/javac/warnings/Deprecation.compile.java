// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/Deprecation.java
class Compile6a265aa5f681Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings");
        fixture("Deprecation.noLint.out",
                "- compiler.note.deprecated.filename: Deprecation.java\n- compiler.note.deprecated.recompile\n");
        fixture("Deprecation.java",
                "\n\n\n\n\n\n\n\n\nimport java.io.StringBufferInputStream;\n\n@Deprecated\nclass Deprecation\n{\n}\n\n// control: this class should generate warnings\nclass Deprecation2\n{\n    void m() {\n        Object d = new Deprecation();\n    }\n}\n\n// tests: the warnings that would otherwise be generated should all be suppressed\n@SuppressWarnings(\"deprecation\")\nclass Deprecation3\n{\n    void m() {\n        Object d = new Deprecation();\n    }\n}\n\nclass Deprecation4\n{\n    @SuppressWarnings(\"deprecation\")\n    void m() {\n        Object d = new Deprecation();\n    }\n}\n\nclass Deprecation5\n{\n    void m() {\n        @SuppressWarnings(\"deprecation\")\n            class Inner {\n                void m() {\n                    Object d = new Deprecation();\n                }\n            }\n    }\n}\n\n// this class should produce warnings because @SuppressWarnings should not be inherited\nclass Deprecation6 extends Deprecation3\n{\n    void m() {\n        Object d = new Deprecation();\n    }\n}\n");
        fixture("Deprecation.lintDeprecation.out",
                "Deprecation.java:21:24: compiler.warn.has.been.deprecated: Deprecation, compiler.misc.unnamed.package\nDeprecation.java:58:24: compiler.warn.has.been.deprecated: Deprecation, compiler.misc.unnamed.package\n2 warnings\n");
        fixture("Deprecation.lintDeprecation8.out",
                "Deprecation.java:10:15: compiler.warn.has.been.deprecated: java.io.StringBufferInputStream, java.io\nDeprecation.java:21:24: compiler.warn.has.been.deprecated: Deprecation, compiler.misc.unnamed.package\nDeprecation.java:58:24: compiler.warn.has.been.deprecated: Deprecation, compiler.misc.unnamed.package\n3 warnings\n");
        checkCompile(false, "Deprecation.noLint.out", "-XDrawDiagnostics", "Deprecation.java");
        checkCompile(false, "Deprecation.lintDeprecation.out", "-Xlint:deprecation", "-XDrawDiagnostics", "Deprecation.java");
        checkCompile(false, "Deprecation.lintDeprecation.out", "-Xlint:deprecation,-options", "--release", "9", "-XDrawDiagnostics", "Deprecation.java");
        checkCompile(false, "Deprecation.lintDeprecation8.out", "-Xlint:deprecation,-options", "--release", "8", "-XDrawDiagnostics", "Deprecation.java");
    }
}
