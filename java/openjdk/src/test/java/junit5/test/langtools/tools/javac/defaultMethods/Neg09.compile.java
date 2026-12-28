// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/Neg09.java
class Compile91b5cd995ebcTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods");
        fixture("Neg09.out",
                "Neg09.java:17:12: compiler.warn.override.unchecked.ret: (compiler.misc.unchecked.implement: m(), Neg09.C1, m(), Neg09.I), java.util.List, java.util.List<java.lang.String>\nNeg09.java:20:21: compiler.warn.override.unchecked.ret: (compiler.misc.unchecked.implement: m(), Neg09.C3, m(), Neg09.I), java.util.List, java.util.List<java.lang.String>\n- compiler.err.warnings.and.werror\n1 error\n2 warnings\n");
        fixture("Neg09.java",
                "\n\n\n\n\nimport java.util.List;\n\nclass Neg09 {\n    interface I {\n        default List<String> m() { return null; }\n    }\n\n    static class C1 {\n        public List m() { return null; } //unchecked (return) override\n    }\n\n    static class C2 extends C1 implements I { }\n\n    static class C3 implements I {\n        public List m() { return null; } //unchecked (return) override\n    }\n}\n");
        checkCompile(true, "Neg09.out", "-Werror", "-Xlint:unchecked", "-XDrawDiagnostics", "Neg09.java");
    }
}
