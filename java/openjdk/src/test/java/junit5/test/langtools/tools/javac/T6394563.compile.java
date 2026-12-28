// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T6394563.java
class Compile096d2204c3c1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T6394563.note.out",
                "- compiler.note.deprecated.filename: T6394563.java\n- compiler.note.deprecated.recompile\n");
        fixture("T6394563.java",
                "\n\n\n\n\n\n\n\n\nclass T6394563 {\n    void useDeprecated() {\n        deprecated.foo();\n    }\n}\n\nclass deprecated {\n    /** @deprecated */ static void foo() { }\n}\n");
        fixture("T6394563.warn.out",
                "T6394563.java:12:19: compiler.warn.has.been.deprecated: foo(), deprecated\n1 warning\n");
        checkCompile(false, "T6394563.note.out", "-XDrawDiagnostics", "-nowarn", "T6394563.java");
        checkCompile(false, "T6394563.warn.out", "-XDrawDiagnostics", "-Xlint", "-nowarn", "T6394563.java");
    }
}
