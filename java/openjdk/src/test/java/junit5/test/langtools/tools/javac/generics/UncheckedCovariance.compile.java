// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/UncheckedCovariance.java
class Compile1d80a11c99cfTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("UncheckedCovariance.java",
                "\n\n\n\n\n\n\n\n\n\nclass UncheckedCovariance {\n    static class Box<T> { }\n    static class A {\n        Box<Integer> f() { return null; }\n    }\n    static class B extends A {\n        Box f() { return null; }\n    }\n}\n");
        fixture("UncheckedCovariance.out",
                "UncheckedCovariance.java:17:13: compiler.warn.override.unchecked.ret: (compiler.misc.unchecked.override: f(), UncheckedCovariance.B, f(), UncheckedCovariance.A), UncheckedCovariance.Box, UncheckedCovariance.Box<java.lang.Integer>\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        checkCompile(false, null, "UncheckedCovariance.java");
        checkCompile(true, "UncheckedCovariance.out", "-XDrawDiagnostics", "-Xlint:unchecked", "-Werror", "UncheckedCovariance.java");
    }
}
