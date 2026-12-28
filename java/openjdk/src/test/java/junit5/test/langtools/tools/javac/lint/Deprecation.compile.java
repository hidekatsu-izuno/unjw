// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lint/Deprecation.java
class Compilec18084d08cd2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lint");
        fixture("Deprecation.out",
                "Deprecation.java:11:1: compiler.warn.missing.deprecated.annotation\n- compiler.err.warnings.and.werror\nDeprecation.java:14:17: compiler.warn.has.been.deprecated: A, compiler.misc.unnamed.package\n1 error\n2 warnings\n");
        fixture("Deprecation.java",
                "\n\n\n\n\n\n\n\n\n/** @deprecated */\nclass A {\n}\n\nclass B extends A {\n}\n");
        checkCompile(true, "Deprecation.out", "-XDrawDiagnostics", "-Xlint:deprecation", "-Werror", "Deprecation.java");
    }
}
