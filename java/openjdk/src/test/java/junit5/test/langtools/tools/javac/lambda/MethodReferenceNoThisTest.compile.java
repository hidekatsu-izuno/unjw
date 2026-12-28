// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReferenceNoThisTest.java
class Compilef97746aaa163Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReferenceNoThisTest.out",
                "MethodReferenceNoThisTest.java:22:15: compiler.err.cant.ref.before.ctor.called: this\n1 error\n");
        fixture("MethodReferenceNoThisTest.java",
                "\n\n\n\n\n\n\nimport java.util.function.Function;\n\nabstract class MethodReferenceNoThisTest_Base {\n  protected MethodReferenceNoThisTest_Base(Function<MethodReferenceNoThisTest_Base, MethodReferenceNoThisTest_AV> x) {}\n}\n\nabstract class MethodReferenceNoThisTest_AV {\n    MethodReferenceNoThisTest_AV(MethodReferenceNoThisTest_Base b) {\n    }\n}\n\npublic class MethodReferenceNoThisTest extends MethodReferenceNoThisTest_Base {\n\n    public MethodReferenceNoThisTest() {\n        super(V::new);\n    }\n\n    private class V extends MethodReferenceNoThisTest_AV {\n\n        V(MethodReferenceNoThisTest_Base b) {\n            super(b);\n        }\n    }\n}");
        checkCompile(true, "MethodReferenceNoThisTest.out", "-XDrawDiagnostics", "MethodReferenceNoThisTest.java");
    }
}
