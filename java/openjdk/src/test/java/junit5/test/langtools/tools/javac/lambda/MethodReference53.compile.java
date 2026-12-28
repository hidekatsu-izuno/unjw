// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference53.java
class Compile50c20c416312Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference53.out",
                "MethodReference53.java:22:11: compiler.err.invalid.mref: kindname.method, (compiler.misc.cant.resolve.location.args: kindname.method, unknown, , , (compiler.misc.location: kindname.class, MethodReference53, null))\n1 error\n");
        fixture("MethodReference53.java",
                "\n\n\n\n\n\n\nclass MethodReference53 {\n\n    interface SAM1 {\n        void m(int i);\n    }\n\n    interface SAM2 {\n        void m(long i);\n    }\n\n    void m(SAM1 s1) { }\n    void m(SAM2 s1) { }\n\n    void test() {\n        m(this::unknown); //should not generate outer resolution diagnostic\n    }\n}\n");
        checkCompile(true, "MethodReference53.out", "-XDrawDiagnostics", "MethodReference53.java");
    }
}
