// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DefiniteAssignment/T4717165.java
class Compilea2d335ae8dd2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/DefiniteAssignment");
        fixture("T4717165.out",
                "T4717165.java:18:9: compiler.err.unreachable.stmt\n1 error\n");
        fixture("T4717165.java",
                "\n\n\n\n\n\n\n\n\nclass T4717165 {\n    void f() {\n        int i;\n        a: try {\n            break a;\n        } finally {\n            return;\n        }\n        i = 12; // unreachable\n    }\n}\n");
        checkCompile(true, "T4717165.out", "-XDrawDiagnostics", "T4717165.java");
    }
}
