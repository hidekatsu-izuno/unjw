// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType22.java
class Compilea074b4c97fe4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType22.out",
                "TargetType22.java:29:21: compiler.warn.unchecked.varargs.non.reifiable.type: A\nTargetType22.java:40:9: compiler.err.ref.ambiguous: call, kindname.method, call(TargetType22.Sam1<java.lang.String>), TargetType22, kindname.method, call(TargetType22.SamX<java.lang.String>), TargetType22\n1 error\n1 warning\n");
        fixture("TargetType22.java",
                "\n\n\n\n\n\n\n\n\nclass TargetType22 {\n\n    interface Sam0 {\n        void m();\n    }\n\n    interface Sam1<A> {\n        void m(A a);\n    }\n\n    interface Sam2<A> {\n        void m(A a1, A a2);\n    }\n\n    interface Sam3<A> {\n        void m(A a1, A a2, A a3);\n    }\n\n    interface SamX<A> {\n        void m(A... as);\n    }\n\n    void call(Sam0 s) { }\n    void call(Sam1<String> s) { }\n    void call(Sam2<String> s) { }\n    void call(Sam3<String> s) { }\n    void call(SamX<String> s) { }\n\n    void test() {\n        call(() -> { });\n        call(a1 -> { }); //ambiguous - both call(Sam1) and call(SamX) match\n        call((a1, a2) -> { });\n        call((a1, a2, a3) -> { });\n    }\n}\n");
        checkCompile(true, "TargetType22.out", "-Xlint:unchecked", "-XDrawDiagnostics", "TargetType22.java");
    }
}
