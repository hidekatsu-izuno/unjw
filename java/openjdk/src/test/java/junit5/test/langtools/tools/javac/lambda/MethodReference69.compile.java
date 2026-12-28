// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference69.java
class Compiledc1a4f0480abTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference69.out",
                "MethodReference69.java:19:12: compiler.err.invalid.mref: kindname.method, (compiler.misc.cant.resolve.location.args: kindname.method, getName, , , (compiler.misc.location: kindname.class, MethodReference69.Foo, null))\n1 error\n");
        fixture("MethodReference69.java",
                "\n\n\n\n\n\nclass MethodReference69 {\n    interface F<X> {\n        String m(Integer x1, X x2);\n    }\n\n    static class Foo {\n        String getNameAt(Integer i) { return \"\"; }\n    }\n\n    <Z> void g(F<Z> fz) { }\n\n    void test() {\n         g(Foo::getName);\n    }\n}\n");
        checkCompile(true, "MethodReference69.out", "-XDrawDiagnostics", "MethodReference69.java");
    }
}
