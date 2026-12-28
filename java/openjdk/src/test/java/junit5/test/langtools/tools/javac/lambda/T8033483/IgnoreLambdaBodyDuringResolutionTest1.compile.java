// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/T8033483/IgnoreLambdaBodyDuringResolutionTest1.java
class Compilee282d452e6e4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/T8033483");
        fixture("IgnoreLambdaBodyDuringResolutionTest1.out",
                "IgnoreLambdaBodyDuringResolutionTest1.java:29:9: compiler.err.ref.ambiguous: foo, kindname.method, foo(IgnoreLambdaBodyDuringResolutionTest1.B), IgnoreLambdaBodyDuringResolutionTest1, kindname.method, foo(IgnoreLambdaBodyDuringResolutionTest1.C), IgnoreLambdaBodyDuringResolutionTest1\n1 error\n");
        fixture("IgnoreLambdaBodyDuringResolutionTest1.java",
                "\n\n\n\n\n\n\nclass IgnoreLambdaBodyDuringResolutionTest1 {\n    interface SAM<T> {\n        T action(T t);\n    }\n\n    <T> T m(SAM<T> op) {\n        return null;\n    }\n\n    class B {\n        B x() {\n            return this;\n        }\n    }\n\n    class C {}\n\n    void foo(B arg) {}\n    void foo(C arg) {}\n\n    void bar() {\n        foo(m(arg -> new B()));\n    }\n}\n");
        checkCompile(true, "IgnoreLambdaBodyDuringResolutionTest1.out", "-XDrawDiagnostics", "IgnoreLambdaBodyDuringResolutionTest1.java");
    }
}
