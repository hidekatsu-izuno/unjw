// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference25.java
class Compile6ff84a23ab18Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference25.out",
                "MethodReference25.java:25:9: compiler.err.ref.ambiguous: call, kindname.method, call(int,MethodReference25.SAM1), MethodReference25, kindname.method, call(int,MethodReference25.SAM2), MethodReference25\n1 error\n");
        fixture("MethodReference25.java",
                "\n\n\n\n\n\n\n\nclass MethodReference25 {\n\n    static void m(Integer i) { }\n\n    interface SAM1 {\n        void m(int x);\n    }\n\n    interface SAM2 {\n        void m(Integer x);\n    }\n\n    static void call(int i, SAM1 s) { s.m(i);  }\n    static void call(int i, SAM2 s) { s.m(i);  }\n\n    public static void meth() {\n        call(1, MethodReference25::m); //ambiguous\n    }\n}\n");
        checkCompile(true, "MethodReference25.out", "-XDrawDiagnostics", "MethodReference25.java");
    }
}
