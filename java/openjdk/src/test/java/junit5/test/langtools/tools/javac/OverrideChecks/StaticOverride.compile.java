// OpenJDK 25 compiler fixture: test/langtools/tools/javac/OverrideChecks/StaticOverride.java
class Compileb4bbf767f4daTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/OverrideChecks");
        fixture("StaticOverride.out",
                "StaticOverride.java:20:1: compiler.err.override.static: (compiler.misc.cant.implement: f(), C, f(), I)\n1 error\n");
        fixture("StaticOverride.java",
                "\n\n\n\n\n\n\n\n\ninterface I{\n  int f();\n}\n\nclass C {\n    public static int f() {\n        return 7;\n    }\n}\n\nclass StaticOverride extends C implements I { }\n");
        checkCompile(true, "StaticOverride.out", "-XDrawDiagnostics", "StaticOverride.java");
    }
}
