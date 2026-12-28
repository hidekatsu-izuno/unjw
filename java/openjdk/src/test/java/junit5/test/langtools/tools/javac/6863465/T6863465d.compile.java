// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6863465/T6863465d.java
class Compile7d458e8b56e5Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6863465");
        fixture("T6863465d.out",
                "T6863465d.java:13:47: compiler.err.cant.resolve.location: kindname.class, w, , , (compiler.misc.location: kindname.class, T6863465d.c, null)\nT6863465d.java:11:12: compiler.err.cyclic.inheritance: T6863465d.c\n2 errors\n");
        fixture("T6863465d.java",
                "\n\n\n\n\n\n\n\nclass T6863465d {\n    static class a { static interface b { static interface d {} } }\n    static class c extends a implements z.y, z.d {}\n    static class x { static interface y { static interface w {} } }\n    static class z extends x implements c.b, c.w {}\n}\n");
        checkCompile(true, "T6863465d.out", "-XDrawDiagnostics", "T6863465d.java");
    }
}
