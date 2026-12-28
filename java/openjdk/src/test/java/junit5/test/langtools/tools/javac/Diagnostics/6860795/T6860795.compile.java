// OpenJDK 25 compiler fixture: test/langtools/tools/javac/Diagnostics/6860795/T6860795.java
class Compile393d1d37d409Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/Diagnostics/6860795");
        fixture("T6860795.out",
                "T6860795.java:10:27: compiler.err.already.defined: kindname.variable, x, kindname.method, foo\n1 error\n");
        fixture("T6860795.java",
                "\n\n\n\n\n\n\n\nclass Test {\n    void foo(float x, int x) {}\n}\n");
        checkCompile(true, "T6860795.out", "-XDrawDiagnostics", "T6860795.java");
    }
}
