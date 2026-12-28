// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference47.java
class Compile377640598165Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference47.out",
                "MethodReference47.java:30:9: compiler.err.ref.ambiguous: g2, kindname.method, g2(MethodReference47.SAM1), MethodReference47, kindname.method, g2(MethodReference47.SAM2), MethodReference47\n1 error\n");
        fixture("MethodReference47.java",
                "\n\n\n\n\n\n\npublic class MethodReference47 {\n\n    interface SAM1 {\n       void m(Integer s);\n    }\n\n    interface SAM2 {\n       void m(Integer s);\n    }\n\n    static class Foo<X extends Number> {\n        Foo(X x) { }\n    }\n\n    static <X extends Number> void m(X fx) { }\n\n    static void g1(SAM1 s) { }\n    static void g2(SAM1 s) { }\n    static void g2(SAM2 s) { }\n\n    public static void meth() {\n        g1(MethodReference47::m);\n        g2(MethodReference47::m);\n    }\n}\n");
        checkCompile(true, "MethodReference47.out", "-XDrawDiagnostics", "MethodReference47.java");
    }
}
