// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T4994049/DeprecatedYES.java
class Compile757611fa3f9bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T4994049");
        fixture("DeprecatedYES.java",
                "\n\n\n\n\n\n\n\n\nclass A {\n    /**@deprecated*/\n    void foo() {\n    }\n}\n\nclass B {\n    void bar(A a) {\n        a.foo();\n    }\n}\n");
        fixture("DeprecatedYES.out",
                "DeprecatedYES.java:12:10: compiler.warn.missing.deprecated.annotation\n- compiler.err.warnings.and.werror\nDeprecatedYES.java:18:10: compiler.warn.has.been.deprecated: foo(), A\n1 error\n2 warnings\n");
        checkCompile(false, null, "-Xlint:deprecation", "DeprecatedYES.java");
        checkCompile(true, "DeprecatedYES.out", "-XDrawDiagnostics", "-Werror", "-Xlint:deprecation", "DeprecatedYES.java");
    }
}
