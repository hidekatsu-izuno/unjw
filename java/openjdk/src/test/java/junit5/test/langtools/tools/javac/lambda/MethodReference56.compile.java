// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference56.java
class Compileb3ffee7bbc2bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference56.out",
                "MethodReference56.java:13:28: compiler.err.invalid.mref: kindname.method, (compiler.misc.static.mref.with.targs)\nMethodReference56.java:16:28: compiler.err.invalid.mref: kindname.method, (compiler.misc.static.mref.with.targs)\n2 errors\n");
        fixture("MethodReference56.java",
                "\n\n\n\n\n\nclass MethodReference56<X> {\n\n    interface V {\n        void m(Object o);\n    }\n\n    V v = MethodReference56<String>::m;\n\n    void test() {\n        g(MethodReference56<String>::m);\n    }\n\n    void g(V v) { }\n\n    static void m(Object o) { };\n}\n");
        checkCompile(true, "MethodReference56.out", "-XDrawDiagnostics", "MethodReference56.java");
    }
}
