// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6863465/T6863465b.java
class Compile0ae91d57171cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6863465");
        fixture("T6863465b.out",
                "T6863465b.java:11:12: compiler.err.cyclic.inheritance: T6863465b.c\n1 error\n");
        fixture("T6863465b.java",
                "\n\n\n\n\n\n\n\nclass T6863465b {\n    static class a { static interface b { static interface d {} } }\n    static class c extends a implements z.y, z.d {}\n    static class x { static interface y {} }\n    static class z extends x implements c.b {}\n}\n");
        checkCompile(true, "T6863465b.out", "-XDrawDiagnostics", "T6863465b.java");
    }
}
