// OpenJDK 25 compiler fixture: test/langtools/tools/javac/Diagnostics/6722234/T6722234c.java
class Compileee7080e1e1b8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/Diagnostics/6722234");
        fixture("T6722234c.out",
                "T6722234c.java:14:9: compiler.err.cant.apply.symbol: kindname.method, m, T6722234c.String, java.lang.String, kindname.class, T6722234c, (compiler.misc.infer.no.conforming.assignment.exists: T, (compiler.misc.inconvertible.types: java.lang.String, T6722234c.String))\n1 error\n");
        fixture("T6722234c.java",
                "\n\n\n\n\n\n\n\nclass T6722234c {\n    static class String {}\n    <T> void m(String s2) {}\n\n    void test() {\n        m(\"\");\n    }\n}\n");
        checkCompile(true, "T6722234c.out", "-XDrawDiagnostics", "--diags=formatterOptions=simpleNames", "T6722234c.java");
    }
}
