// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType23.java
class Compile725a63361d36Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType23.out",
                "TargetType23.java:39:9: compiler.err.ref.ambiguous: call, kindname.method, call(TargetType23.Sam1), TargetType23, kindname.method, call(TargetType23.Sam2), TargetType23\n1 error\n");
        fixture("TargetType23.java",
                "\n\n\n\n\n\n\n\n\nclass TargetType23 {\n\n    interface Sam0 {\n        void m();\n    }\n\n    interface Sam1 {\n        int m();\n    }\n\n    interface Sam2 {\n        String m();\n    }\n\n    interface Sam3<A> {\n        A m();\n    }\n\n\n    void call(Sam0 s) { }\n    void call(Sam1 s) { }\n    void call(Sam2 s) { }\n    <Z> void call(Sam3<Z> s) { }\n\n    void call2(Sam0 s) { }\n    void call2(Sam2 s) { }\n    <Z> void call2(Sam3<Z> s) { }\n\n    void test() {\n        call(()-> { throw new RuntimeException(); }); // ambiguous - call(Sam1) vs. call(Sam2)\n        call2(()-> { throw new RuntimeException(); }); // ok\n    }\n}\n");
        checkCompile(true, "TargetType23.out", "-XDrawDiagnostics", "TargetType23.java");
    }
}
