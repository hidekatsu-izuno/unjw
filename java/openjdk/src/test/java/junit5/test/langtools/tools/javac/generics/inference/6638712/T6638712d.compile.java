// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/6638712/T6638712d.java
class Compile6f423fd2edd2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/6638712");
        fixture("T6638712d.out",
                "T6638712d.java:16:9: compiler.err.cant.apply.symbol: kindname.method, m, U,java.util.List<java.util.List<U>>, int,java.util.List<java.util.List<java.lang.String>>, kindname.class, T6638712d, (compiler.misc.incompatible.bounds: U, (compiler.misc.eq.bounds: java.lang.String), (compiler.misc.lower.bounds: java.lang.Integer))\n1 error\n");
        fixture("T6638712d.java",
                "\n\n\n\n\n\n\n\nimport java.util.*;\n\npublic class T6638712d {\n\n    <U> U m(U u, List<List<U>> list) { return null; }\n\n    void test(List<List<String>> lls) {\n        m(1, lls);\n    }\n}\n");
        checkCompile(true, "T6638712d.out", "-XDrawDiagnostics", "T6638712d.java");
    }
}
