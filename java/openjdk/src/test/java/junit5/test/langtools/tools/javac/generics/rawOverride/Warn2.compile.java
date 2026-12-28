// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/rawOverride/Warn2.java
class Compilee166326e5c15Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/rawOverride");
        fixture("Warn2.java",
                "\n\n\n\n\n\n\n\n\n\n\ninterface I3 {\n    <T> T foo();\n}\n\nclass C3 implements I3 {\n    public Object foo() { return null; }\n}\n");
        fixture("Warn2.out",
                "Warn2.java:17:19: compiler.warn.override.unchecked.ret: (compiler.misc.unchecked.implement: foo(), C3, <T>foo(), I3), java.lang.Object, T\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        checkCompile(false, null, "Warn2.java");
        checkCompile(true, "Warn2.out", "-XDrawDiagnostics", "-Xlint:unchecked", "-Werror", "Warn2.java");
    }
}
