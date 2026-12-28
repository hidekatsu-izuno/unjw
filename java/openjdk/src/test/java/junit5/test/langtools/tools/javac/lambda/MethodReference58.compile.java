// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference58.java
class Compile061538cd0b49Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference58.out",
                "MethodReference58.java:18:23: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.method, (compiler.misc.cant.apply.symbol: kindname.method, g, Z, X, kindname.class, MethodReference58, (compiler.misc.incompatible.bounds: Z, (compiler.misc.upper.bounds: java.lang.Number), (compiler.misc.lower.bounds: X))))\n1 error\n");
        fixture("MethodReference58.java",
                "\n\n\n\n\n\nclass MethodReference58 {\n\n    interface F_Object {\n        <X> void m(X x);\n    }\n\n    interface F_Integer {\n        <X extends Integer> void m(X x);\n    }\n\n    void test() {\n        F_Object f1 = this::g; //incompatible bounds\n        F_Integer f2 = this::g; //ok\n    }\n\n    <Z extends Number> void g(Z z) { }\n}\n");
        checkCompile(true, "MethodReference58.out", "-XDrawDiagnostics", "MethodReference58.java");
    }
}
