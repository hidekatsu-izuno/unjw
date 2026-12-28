// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lint/JdkInternalAbuseOfVbc.java
class Compileeeedfc94f250Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lint");
        fixture("JdkInternalAbuseOfVbc.out",
                "SomeVbc.java:15:13: compiler.warn.attempt.to.synchronize.on.instance.of.value.based.class\n- compiler.err.warnings.and.werror\nSomeVbc.java:26:13: compiler.warn.attempt.to.synchronize.on.instance.of.value.based.class\nJdkInternalAbuseOfVbc.java:17:13: compiler.warn.attempt.to.synchronize.on.instance.of.value.based.class\n1 error\n3 warnings\n");
        fixture("SomeVbc.java",
                "/* /nodynamiccopyright/ */\n\npackage java.lang;\n\n@jdk.internal.ValueBased\npublic final class SomeVbc {\n\n    public SomeVbc() {}\n\n    final String ref = \"String\";\n\n    void abuseVbc() {\n\n        synchronized(ref) {           // OK\n            synchronized (this) {     // WARN\n            }\n        }\n    }\n}\n\nfinal class AuxilliaryAbuseOfVbc {\n\n    void abuseVbc(SomeVbc vbc) {\n\n        synchronized(this) {           // OK\n            synchronized (vbc) {       // WARN\n            }\n        }\n    }\n}\n\n");
        fixture("JdkInternalAbuseOfVbc.java",
                "\n\n\n\n\n\n\npackage java.lang;\n\npublic final class JdkInternalAbuseOfVbc {\n\n    public JdkInternalAbuseOfVbc() {}\n\n    void abuseVbc(SomeVbc vbc) {\n\n        synchronized(this) {           // OK\n            synchronized (vbc) {       // WARN\n            }\n        }\n    }\n}\n\n");
        checkCompile(true, "JdkInternalAbuseOfVbc.out", "--patch-module", "java.base=${test.src}", "-XDrawDiagnostics", "-Werror", "-Xlint", "SomeVbc.java", "JdkInternalAbuseOfVbc.java");
    }
}
