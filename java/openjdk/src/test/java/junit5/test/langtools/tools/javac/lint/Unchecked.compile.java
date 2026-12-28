// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lint/Unchecked.java
class Compile6d46b0dceab2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lint");
        fixture("Unchecked.out",
                "Unchecked.java:12:32: compiler.warn.prob.found.req: (compiler.misc.unchecked.assign), Unchecked, Unchecked<java.lang.String>\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("Unchecked.java",
                "\n\n\n\n\n\n\n\n\nclass Unchecked<T> {\n    void f(Unchecked u) {\n        Unchecked<String> us = u;\n    }\n}\n");
        checkCompile(true, "Unchecked.out", "-XDrawDiagnostics", "-Xlint:unchecked", "-Werror", "Unchecked.java");
    }
}
