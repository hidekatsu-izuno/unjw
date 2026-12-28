// OpenJDK 25 compiler fixture: test/langtools/tools/javac/depOverrides/doccomment/Test3.java
class Compileba19e6f536bbTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/depOverrides/doccomment");
        fixture("Test3.out",
                "Test3.java:11:14: compiler.warn.missing.deprecated.annotation\nTest3.java:18:1: compiler.warn.has.been.deprecated: m(), LibInterface\n2 warnings\n");
        fixture("Test3.java",
                "\n\n\n\n\n\n\n\ninterface LibInterface {\n    /** @deprecated */\n        void m();\n}\n\nclass LibClass {\n    public void m() { }\n}\n\nclass Test3 extends LibClass implements LibInterface {\n}\n");
        checkCompile(false, "Test3.out", "-XDrawDiagnostics", "-Xlint:deprecation", "Test3.java");
    }
}
