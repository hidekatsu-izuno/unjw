// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType41.java
class Compile5cb042f53401Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType41.out",
                "TargetType41.java:13:9: compiler.err.cant.apply.symbol: kindname.method, m, java.lang.String,java.util.List<java.lang.String>, int,java.util.ArrayList<java.lang.Object>, kindname.class, TargetType41, (compiler.misc.infer.no.conforming.assignment.exists: X, (compiler.misc.inconvertible.types: int, java.lang.String))\n1 error\n");
        fixture("TargetType41.java",
                "\n\n\n\n\n\n\n\nclass TargetType41 {\n    <X> void m(String s, java.util.List<String> lx) { }\n\n    void test() {\n        m(1, new java.util.ArrayList<>());\n    }\n}\n");
        checkCompile(true, "TargetType41.out", "-XDrawDiagnostics", "TargetType41.java");
    }
}
