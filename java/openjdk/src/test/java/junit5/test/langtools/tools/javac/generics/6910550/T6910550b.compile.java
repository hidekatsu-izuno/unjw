// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6910550/T6910550b.java
class Compile64914d7d3ac4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6910550");
        fixture("T6910550b.out",
                "T6910550b.java:12:10: compiler.err.name.clash.same.erasure: m(Y), m(X)\nT6910550b.java:13:10: compiler.err.name.clash.same.erasure: m(Z), m(X)\n2 errors\n");
        fixture("T6910550b.java",
                "\n\n\n\n\n\n\n\n\nclass T6910550b<X, Y, Z> {\n    void m(X x) {}\n    void m(Y y) {}\n    void m(Z y) {}\n\n    { m(null); }\n}\n");
        checkCompile(true, "T6910550b.out", "-XDrawDiagnostics", "T6910550b.java");
    }
}
