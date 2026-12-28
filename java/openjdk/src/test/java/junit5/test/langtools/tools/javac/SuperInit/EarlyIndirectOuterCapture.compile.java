// OpenJDK 25 compiler fixture: test/langtools/tools/javac/SuperInit/EarlyIndirectOuterCapture.java
class Compile738840772666Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/SuperInit");
        fixture("EarlyIndirectOuterCapture.out",
                "EarlyIndirectOuterCapture.java:21:60: compiler.err.cant.ref.before.ctor.called: this\n1 error\n");
        fixture("EarlyIndirectOuterCapture.java",
                "\n\n\n\n\n\n\npublic class EarlyIndirectOuterCapture {\n\n    EarlyIndirectOuterCapture() {\n        this(null);\n    }\n\n    EarlyIndirectOuterCapture(InnerSuperclass inner) { }\n\n    class InnerSuperclass { }\n\n    static class InnerOuter extends EarlyIndirectOuterCapture {     // accessible\n        class InnerInnerOuter extends EarlyIndirectOuterCapture {   // not accessible\n            InnerInnerOuter() {\n                super(/* which enclosing instance here ? */new InnerSuperclass() { });\n            }\n\n            InnerInnerOuter(boolean b) {\n                super(InnerOuter.this.new InnerSuperclass() { }); // ok, explicit\n            }\n        }\n    }\n}\n");
        checkCompile(true, "EarlyIndirectOuterCapture.out", "-XDrawDiagnostics", "EarlyIndirectOuterCapture.java");
    }
}
