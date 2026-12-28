// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6910550/T6910550c.java
class Compilea50e627da36dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6910550");
        fixture("T6910550c.out",
                "T6910550c.java:12:10: compiler.err.array.and.varargs: m(java.lang.Object...), m(java.lang.Object[]), T6910550c\n1 error\n");
        fixture("T6910550c.java",
                "\n\n\n\n\n\n\n\n\nclass T6910550c {\n    void m(Object[] x) {}\n    void m(Object... x) {}\n\n    { m(); }\n    { m(null); }\n    { m(null, null); }\n    { m(null, null, null); }\n}\n");
        checkCompile(true, "T6910550c.out", "-XDrawDiagnostics", "T6910550c.java");
    }
}
