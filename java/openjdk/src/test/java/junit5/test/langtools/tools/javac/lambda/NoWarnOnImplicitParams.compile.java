// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/NoWarnOnImplicitParams.java
class Compiledeb937be356cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("NoWarnOnImplicitParams.out",
                "NoWarnOnImplicitParams.java:13:22: compiler.warn.raw.class.use: java.util.List, java.util.List<E>\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("NoWarnOnImplicitParams.java",
                "\n\n\n\n\n\nimport java.util.List;\n\nclass NoWarnOnImplicitParams {\n\n    public void testRawMerge(List<String> ls) {\n        R12 r12_1 = l->\"Foo\";\n        R12 r12_2 = (List l)->\"Foo\";\n    }\n\n    interface R1 {\n        Object m(List<String> ls);\n    }\n\n    @SuppressWarnings(\"rawtypes\")\n    interface R2 {\n        String m(List l);\n    }\n\n    interface R12 extends R1, R2 {}\n}\n");
        checkCompile(true, "NoWarnOnImplicitParams.out", "-Xlint:rawtypes", "-Werror", "-XDrawDiagnostics", "NoWarnOnImplicitParams.java");
    }
}
