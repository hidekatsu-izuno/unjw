// OpenJDK 25 compiler fixture: test/langtools/tools/javac/declaration/method/MethodVoidParameter.java
class Compile2e3df47d2858Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/declaration/method");
        fixture("MethodVoidParameter.out",
                "MethodVoidParameter.java:7:17: compiler.err.void.not.allowed.here\nMethodVoidParameter.java:8:17: compiler.err.void.not.allowed.here\n2 errors\n");
        fixture("MethodVoidParameter.java",
                "\n\n\n\n\npublic class MethodVoidParameter {\n    void method(void v) { }\n    void method(void... v) { }\n}\n");
        checkCompile(true, "MethodVoidParameter.out", "-XDrawDiagnostics", "MethodVoidParameter.java");
    }
}
