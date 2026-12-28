// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6758789/T6758789a.java
class Compile36260aa29021Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6758789");
        fixture("T6758789a.out",
                "T6758789a.java:14:9: compiler.err.cant.apply.symbol: kindname.method, m1, compiler.misc.no.args, int, kindname.class, T6758789a, (compiler.misc.arg.length.mismatch)\nT6758789a.java:15:9: compiler.err.cant.apply.symbol: kindname.method, m2, int, compiler.misc.no.args, kindname.class, T6758789a, (compiler.misc.arg.length.mismatch)\n2 errors\n");
        fixture("T6758789a.java",
                "\n\n\n\n\n\n\n\n\nclass T6758789a {\n    void m1() {}\n    void m2(int i) {}\n    void test() {\n        m1(1);\n        m2();\n    }\n}\n");
        checkCompile(true, "T6758789a.out", "-XDrawDiagnostics", "T6758789a.java");
    }
}
