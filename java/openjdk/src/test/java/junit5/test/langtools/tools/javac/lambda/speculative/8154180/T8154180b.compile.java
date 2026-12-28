// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/speculative/8154180/T8154180b.java
class Compile6a8dbc25aeebTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/speculative/8154180");
        fixture("T8154180b.out",
                "T8154180b.java:21:9: compiler.err.ref.ambiguous: m, kindname.method, m(T8154180b.Foo1), T8154180b, kindname.method, m(T8154180b.Foo2), T8154180b\nT8154180b.java:22:9: compiler.err.ref.ambiguous: m, kindname.method, m(T8154180b.Foo1), T8154180b, kindname.method, m(T8154180b.Foo2), T8154180b\nT8154180b.java:23:9: compiler.err.ref.ambiguous: m, kindname.method, m(T8154180b.Foo1), T8154180b, kindname.method, m(T8154180b.Foo2), T8154180b\nT8154180b.java:24:9: compiler.err.ref.ambiguous: m, kindname.method, m(T8154180b.Foo1), T8154180b, kindname.method, m(T8154180b.Foo2), T8154180b\nT8154180b.java:25:9: compiler.err.ref.ambiguous: m, kindname.method, m(T8154180b.Foo1), T8154180b, kindname.method, m(T8154180b.Foo2), T8154180b\n5 errors\n");
        fixture("T8154180b.java",
                "\n\n\n\n\n\nclass T8154180b {\n    interface Foo1 {\n       Object m(String s);\n    }\n\n    interface Foo2 {\n       String m(String s);\n    }\n\n\n    void m(Foo1 f1) { }\n    void m(Foo2 f2) { }\n\n    void test() {\n        m(x->\"\");\n        m((x->\"\"));\n        m(true ? x -> \"\" : x -> \"\");\n        m((true ? x -> \"\" : x -> \"\"));\n        m((true ? (x -> \"\") : (x -> \"\")));\n    }\n}\n");
        checkCompile(true, "T8154180b.out", "-XDrawDiagnostics", "T8154180b.java");
    }
}
