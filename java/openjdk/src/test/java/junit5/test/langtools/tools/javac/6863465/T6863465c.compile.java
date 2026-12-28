// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6863465/T6863465c.java
class Compileded48c676ffdTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6863465");
        fixture("T6863465c.out",
                "T6863465c.java:13:47: compiler.err.cant.resolve.location: kindname.class, d, , , (compiler.misc.location: kindname.class, T6863465c.z, null)\nT6863465c.java:11:12: compiler.err.cyclic.inheritance: T6863465c.z\n2 errors\n");
        fixture("T6863465c.java",
                "\n\n\n\n\n\n\n\nclass T6863465c {\n    static class x { static interface y {} }\n    static class z extends x implements c.b {}\n    static class a { static interface b { static interface d {} } }\n    static class c extends a implements z.y, z.d {}\n}\n");
        checkCompile(true, "T6863465c.out", "-XDrawDiagnostics", "T6863465c.java");
    }
}
