// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8016099/UncheckedWarningRegressionTest.java
class Compile4e579fc91198Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8016099");
        fixture("UncheckedWarningRegressionTest.java",
                "\n\n\n\n\n\n\n\npublic class UncheckedWarningRegressionTest {\n    <T> void suppressedWarningsFinalInitializer() {\n        @SuppressWarnings(\"unchecked\")\n        T[] tt = (T[]) FINAL_EMPTY_ARRAY;\n    }\n\n    final Object[] FINAL_EMPTY_ARRAY = {};\n\n    <T> void finalInitializer() {\n        T[] tt = (T[]) FINAL_EMPTY_ARRAY;\n    }\n\n    <T> void suppressedWarningsNonFinalInitializer() {\n        @SuppressWarnings(\"unchecked\")\n        T[] tt = (T[]) NON_FINAL_EMPTY_ARRAY;\n    }\n\n    Object[] NON_FINAL_EMPTY_ARRAY = {};\n\n    <T> void nonFinalInitializer() {\n        T[] tt = (T[]) NON_FINAL_EMPTY_ARRAY;\n    }\n\n}\n");
        fixture("UncheckedWarningRegressionTest.out",
                "UncheckedWarningRegressionTest.java:18:24: compiler.warn.prob.found.req: (compiler.misc.unchecked.cast.to.type), java.lang.Object[], T[]\nUncheckedWarningRegressionTest.java:29:24: compiler.warn.prob.found.req: (compiler.misc.unchecked.cast.to.type), java.lang.Object[], T[]\n- compiler.err.warnings.and.werror\n1 error\n2 warnings\n");
        checkCompile(false, null, "UncheckedWarningRegressionTest.java");
        checkCompile(true, "UncheckedWarningRegressionTest.out", "-XDrawDiagnostics", "-Werror", "-Xlint:unchecked", "UncheckedWarningRegressionTest.java");
    }
}
