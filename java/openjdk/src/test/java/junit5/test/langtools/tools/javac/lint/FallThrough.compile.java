// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lint/FallThrough.java
class Compile7e5d1b064c00Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lint");
        fixture("FallThrough.out",
                "FallThrough.java:16:9: compiler.warn.possible.fall-through.into.case\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("FallThrough.java",
                "\n\n\n\n\n\n\n\n\nclass FallThrough {\n    int x;\n    void f(int i) {\n        switch (i) {\n        case 0:\n            x = 0;\n        case 1:\n        case 2:\n            x = 2;\n            break;\n        default:\n            x = 3;\n        }\n    }\n}\n");
        checkCompile(true, "FallThrough.out", "-XDrawDiagnostics", "-Xlint:fallthrough", "-Werror", "FallThrough.java");
    }
}
