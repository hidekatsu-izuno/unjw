// OpenJDK 25 compiler fixture: test/langtools/tools/javac/SuperInit/EarlyInnerAccessErrorMessageTest.java
class Compile38027b85983aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/SuperInit");
        fixture("EarlyInnerAccessErrorMessageTest.out",
                "EarlyInnerAccessErrorMessageTest.java:11:34: compiler.err.cant.ref.before.ctor.called: x\n1 error\n");
        fixture("EarlyInnerAccessErrorMessageTest.java",
                "\n\n\n\n\n\npublic class EarlyInnerAccessErrorMessageTest {\n    int x;\n    EarlyInnerAccessErrorMessageTest() {\n        class Inner {\n            { System.out.println(x); }\n        }\n        super();\n    }\n}\n");
        checkCompile(true, "EarlyInnerAccessErrorMessageTest.out", "-XDrawDiagnostics", "EarlyInnerAccessErrorMessageTest.java");
    }
}
