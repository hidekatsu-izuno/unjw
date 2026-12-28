// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference45.java
class Compile8fcb5607aa67Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference45.out",
                "MethodReference45.java:38:9: compiler.err.ref.ambiguous: g2, kindname.method, g2(MethodReference45.SAM1), MethodReference45, kindname.method, g2(MethodReference45.SAM2), MethodReference45\n1 error\n");
        fixture("MethodReference45.java",
                "\n\n\n\n\n\n\npublic class MethodReference45 {\n\n    static int assertionCount = 0;\n\n    static void assertTrue(boolean cond) {\n        assertionCount++;\n        if (!cond)\n            throw new AssertionError();\n    }\n\n    static class SuperFoo<X> { }\n\n    static class Foo<X extends Number> extends SuperFoo<X> { }\n\n    interface SAM1 {\n        void m();\n    }\n\n    interface SAM2 {\n        void m();\n    }\n\n    static <X extends Number> Foo<X> m() { return null; }\n\n    static void g1(SAM1 s) { }\n    static void g2(SAM1 s) { }\n    static void g2(SAM2 s) { }\n\n    void test() {\n        g1(MethodReference45::m);\n        g2(MethodReference45::m);\n    }\n}\n");
        checkCompile(true, "MethodReference45.out", "-XDrawDiagnostics", "MethodReference45.java");
    }
}
