// OpenJDK 25 compiler fixture: test/langtools/tools/javac/depDocComment/DeprecatedDocComment4.java
class Compilecd20274286d4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/depDocComment");
        fixture("DeprecatedDocComment4.out",
                "DeprecatedDocComment4.java:11:10: compiler.warn.missing.deprecated.annotation\nDeprecatedDocComment4.java:15:10: compiler.warn.missing.deprecated.annotation\nDeprecatedDocComment4.java:19:10: compiler.warn.missing.deprecated.annotation\n- compiler.err.warnings.and.werror\n1 error\n3 warnings\n");
        fixture("DeprecatedDocComment4.java",
                "\n\n\n\n\n\n\nclass DeprecatedDocComment4 {\n    /** @deprecated **/\n    /* block */\n    void test1() {};\n\n    /** @deprecated **/\n    /** double javadoc */\n    void test2() {};\n\n    /** @deprecated **/\n    //line comment\n    void test3() {};\n}\n");
        checkCompile(true, "DeprecatedDocComment4.out", "-XDrawDiagnostics", "-Werror", "-Xlint:dep-ann", "DeprecatedDocComment4.java");
    }
}
