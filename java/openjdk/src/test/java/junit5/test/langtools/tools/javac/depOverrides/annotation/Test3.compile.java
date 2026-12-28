// OpenJDK 25 compiler fixture: test/langtools/tools/javac/depOverrides/annotation/Test3.java
class Compiledd96b2e3ad08Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/depOverrides/annotation");
        fixture("Test3.out",
                "Test3.java:18:1: compiler.warn.has.been.deprecated: m(), LibInterface\n1 warning\n");
        fixture("Test3.java",
                "\n\n\n\n\n\n\n\ninterface LibInterface {\n    @Deprecated\n        void m();\n}\n\nclass LibClass {\n    public void m() { }\n}\n\nclass Test3 extends LibClass implements LibInterface {\n}\n");
        checkCompile(false, "Test3.out", "-XDrawDiagnostics", "-Xlint:deprecation", "Test3.java");
    }
}
