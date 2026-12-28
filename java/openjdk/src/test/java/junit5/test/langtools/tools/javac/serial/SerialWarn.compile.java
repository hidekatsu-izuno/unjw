// OpenJDK 25 compiler fixture: test/langtools/tools/javac/serial/SerialWarn.java
class Compileede819ac1605Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/serial");
        fixture("SerialWarn.java",
                "\n\n\n\n\n\n\n\n\n\nclass SerialWarn extends Throwable {}\n");
        fixture("SerialWarn.out",
                "SerialWarn.java:11:1: compiler.warn.missing.SVUID: SerialWarn\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        checkCompile(false, null, "-Werror", "SerialWarn.java");
        checkCompile(true, "SerialWarn.out", "-XDrawDiagnostics", "-Xlint:serial", "-Werror", "SerialWarn.java");
    }
}
