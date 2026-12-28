// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6910550/T6910550d.java
class Compile3e90743c13bdTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6910550");
        fixture("T6910550d.out",
                "T6910550d.java:12:14: compiler.err.already.defined: kindname.method, <X>m(X), kindname.class, T6910550d\n1 error\n");
        fixture("T6910550d.java",
                "\n\n\n\n\n\n\n\n\nclass T6910550d {\n    <X> void m(X x) {}\n    <Y> void m(Y y) {}\n\n    { m(null); }\n}\n");
        checkCompile(true, "T6910550d.out", "-XDrawDiagnostics", "T6910550d.java");
    }
}
