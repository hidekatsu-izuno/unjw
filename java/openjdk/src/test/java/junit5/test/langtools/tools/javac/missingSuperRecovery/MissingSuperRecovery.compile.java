// OpenJDK 25 compiler fixture: test/langtools/tools/javac/missingSuperRecovery/MissingSuperRecovery.java
class Compile766d8a4c0b36Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/missingSuperRecovery");
        fixture("MissingSuperRecovery.out",
                "MissingSuperRecovery.java:15:43: compiler.err.cant.access: base, (compiler.misc.class.file.not.found: base)\n1 error\n");
        fixture("MissingSuperRecovery.java",
                "\n\n\n\n\n\n\n\n\n\n// Requires \"golden\" class file 'impl.class', which contains\n// a reference to a superclass at a location no longer on the classpath.\n// Note that this test should elicit an error, but should not cause a compiler crash.\n\npublic class MissingSuperRecovery extends impl {\n  private String workdir=\"\";\n}\n");
        checkCompile(true, "MissingSuperRecovery.out", "-XDrawDiagnostics", "MissingSuperRecovery.java");
    }
}
