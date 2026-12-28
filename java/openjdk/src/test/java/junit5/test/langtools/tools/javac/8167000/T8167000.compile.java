// OpenJDK 25 compiler fixture: test/langtools/tools/javac/8167000/T8167000.java
class Compile199a4c040ee7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/8167000");
        fixture("T8167000.out",
                "T8167000.java:31:36: compiler.warn.prob.found.req: (compiler.misc.unchecked.assign), java.util.List, java.util.List<java.lang.String>\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("T8167000.java",
                "\n\n\n\n\n\n\nimport java.util.*;\n\nclass T8167000 {\n\n    interface J {\n        List<Number> getAll(String str);\n    }\n\n    interface K {\n        Collection<Integer> getAll(String str);\n    }\n\n    interface L {\n        List getAll(String str);\n    }\n\n    interface M {\n        Collection getAll(String str);\n    }\n\n\n    static abstract class E implements J, K, L, M {\n        void test() {\n            List<String> l = getAll(\"\"); //check that we get an unchecked warning here\n        }\n    }\n}\n");
        checkCompile(true, "T8167000.out", "-XDrawDiagnostics", "-Werror", "-Xlint:unchecked", "T8167000.java");
    }
}
