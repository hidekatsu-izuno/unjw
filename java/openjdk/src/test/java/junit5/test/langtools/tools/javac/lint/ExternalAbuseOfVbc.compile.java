// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lint/ExternalAbuseOfVbc.java
class Compile913f89ebaee5Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lint");
        fixture("ExternalAbuseOfVbc.out",
                "ExternalAbuseOfVbc.java:21:13: compiler.warn.attempt.to.synchronize.on.instance.of.value.based.class\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("ExternalAbuseOfVbc.java",
                "\n\n\n\n\n\n\n\n\n\n\n\n\npublic final class ExternalAbuseOfVbc {\n\n    final Integer val = Integer.valueOf(42);\n    final String ref = \"String\";\n\n    void abuseVbc() {\n        synchronized(ref) {      // OK\n            synchronized (val) { // WARN\n            }\n        }\n    }\n}\n\n");
        fixture("LintModeOffAbuseOfVbc.out",
                "");
        checkCompile(true, "ExternalAbuseOfVbc.out", "-XDrawDiagnostics", "-Werror", "-Xlint", "ExternalAbuseOfVbc.java");
        checkCompile(true, "ExternalAbuseOfVbc.out", "-XDrawDiagnostics", "-Werror", "-Xlint:all", "ExternalAbuseOfVbc.java");
        checkCompile(true, "ExternalAbuseOfVbc.out", "-XDrawDiagnostics", "-Werror", "-Xlint:synchronization", "ExternalAbuseOfVbc.java");
        checkCompile(true, "ExternalAbuseOfVbc.out", "-XDrawDiagnostics", "-Werror", "-Xlint:identity", "ExternalAbuseOfVbc.java");
        checkCompile(true, "ExternalAbuseOfVbc.out", "--release", "16", "-XDrawDiagnostics", "-Werror", "-Xlint:synchronization", "ExternalAbuseOfVbc.java");
        checkCompile(true, "ExternalAbuseOfVbc.out", "--release", "16", "-XDrawDiagnostics", "-Werror", "-Xlint:identity", "ExternalAbuseOfVbc.java");
        checkCompile(false, "LintModeOffAbuseOfVbc.out", "-XDrawDiagnostics", "-Werror", "-Xlint:-synchronization,-identity", "ExternalAbuseOfVbc.java");
    }
}
