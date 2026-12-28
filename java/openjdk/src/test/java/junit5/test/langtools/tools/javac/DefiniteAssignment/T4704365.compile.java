// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DefiniteAssignment/T4704365.java
class Compile4524d73cca55Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/DefiniteAssignment");
        fixture("T4704365.out",
                "T4704365.java:16:14: compiler.err.var.might.not.have.been.initialized: i\n1 error\n");
        fixture("T4704365.java",
                "\n\n\n\n\n\n\n\n\nclass T4704365 {\n    T4704365() {\n        switch (1) {\n        case 0:\n            final int i = 3; // line 1\n            break;\n        case i: // error: i not definitely assigned\n            break;\n        }\n    }\n}\n");
        checkCompile(true, "T4704365.out", "-XDrawDiagnostics", "T4704365.java");
    }
}
