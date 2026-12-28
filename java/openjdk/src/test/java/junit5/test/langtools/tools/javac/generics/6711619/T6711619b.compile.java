// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6711619/T6711619b.java
class Compile03d4762da97aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6711619");
        fixture("T6711619b.out",
                "T6711619b.java:16:22: compiler.err.report.access: i, private, T6711619b.X1\nT6711619b.java:23:22: compiler.err.report.access: i, private, T6711619b.X2\nT6711619b.java:31:22: compiler.err.report.access: i, private, T6711619b.X3\nT6711619b.java:38:22: compiler.err.report.access: i, private, T6711619b.X4\n4 errors\n");
        fixture("T6711619b.java",
                "\n\n\n\n\n\n\n\n\n\nclass T6711619b {\n    static class X1<E extends X1<E>> {\n         private int i;\n         E e;\n         int f() {\n             return e.i;\n         }\n    }\n\n    static class X2<E extends X2<E>> {\n         static private int i;\n         int f() {\n             return E.i;\n         }\n    }\n\n    static class X3<E extends X3<E> & java.io.Serializable> {\n         private int i;\n         E e;\n         int f() {\n             return e.i;\n         }\n    }\n\n    static class X4<E extends X4<E> & java.io.Serializable> {\n         static private int i;\n         int f() {\n             return E.i;\n         }\n    }\n}\n");
        checkCompile(true, "T6711619b.out", "-XDrawDiagnostics", "T6711619b.java");
    }
}
