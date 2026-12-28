// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/T8175317.java
class Compiledb5d6769af82Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("T8175317.out",
                "T8175317.java:15:10: compiler.warn.unchecked.meth.invocation.applied: kindname.method, m, java.util.function.Supplier<java.util.List<java.lang.String>>, java.util.function.Supplier<java.util.List<java.lang.String>>, kindname.class, T8175317\nT8175317.java:19:42: compiler.warn.prob.found.req: (compiler.misc.unchecked.assign), java.util.List, java.util.List<java.lang.String>\nT8175317.java:23:10: compiler.warn.unchecked.meth.invocation.applied: kindname.method, m, java.util.function.Supplier<java.util.List<java.lang.String>>, java.util.function.Supplier<java.util.List<java.lang.String>>, kindname.class, T8175317\nT8175317.java:27:36: compiler.warn.prob.found.req: (compiler.misc.unchecked.assign), java.util.List, java.util.List<java.lang.String>\n- compiler.err.warnings.and.werror\n1 error\n4 warnings\n");
        fixture("T8175317.java",
                "\n\n\n\n\n\n\nimport java.util.function.*;\nimport java.util.*;\n\nclass T8175317 {\n    void m(Supplier<List<String>> s) { }\n\n    void testMethodLambda(List l) {\n        m(() -> l);\n    }\n\n    void testAssignLambda(List l) {\n        Supplier<List<String>> s = () -> l;\n    }\n\n    void testMethodMref() {\n        m(this::g);\n    }\n\n    void testAssignMref() {\n        Supplier<List<String>> s = this::g;\n    }\n\n    List g() { return null; }\n}\n");
        checkCompile(true, "T8175317.out", "-Werror", "-Xlint:unchecked", "-XDrawDiagnostics", "T8175317.java");
    }
}
