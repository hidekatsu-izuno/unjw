// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6863465/T6863465a.java
class Compilefd15d3f85ef6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6863465");
        fixture("T6863465a.out",
                "T6863465a.java:11:12: compiler.err.cyclic.inheritance: T6863465a.c\n1 error\n");
        fixture("T6863465a.java",
                "\n\n\n\n\n\n\n\nclass T6863465a {\n    static class a { static interface b {} }\n    static class c extends a implements z.y {}\n    static class x { static interface y {} }\n    static class z extends x implements c.b {}\n}\n");
        checkCompile(true, "T6863465a.out", "-XDrawDiagnostics", "T6863465a.java");
    }
}
