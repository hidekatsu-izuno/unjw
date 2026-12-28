// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/forwardRef/TestEnum6.java
class Compilea4959107e464Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum/forwardRef");
        fixture("TestEnum6.out",
                "TestEnum6.java:10:18: compiler.err.illegal.self.ref\n1 error\n");
        fixture("TestEnum6.java",
                "\n\n\n\n\n\n\n\npublic enum TestEnum6 {\n    AAA(TestEnum6.AAA);\n    TestEnum6(TestEnum6 e) {\n    }\n}\n");
        checkCompile(true, "TestEnum6.out", "-XDrawDiagnostics", "TestEnum6.java");
    }
}
