// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/7177306/T7177306a.java
class Compile675a9258e30dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/7177306");
        fixture("T7177306a.out",
                "T7177306a.java:13:33: compiler.warn.unchecked.meth.invocation.applied: kindname.method, m, java.util.List<E>, java.util.List, kindname.class, T7177306a\nT7177306a.java:13:34: compiler.warn.prob.found.req: (compiler.misc.unchecked.assign), java.util.List, java.util.List<E>\nT7177306a.java:13:33: compiler.warn.prob.found.req: (compiler.misc.unchecked.assign), T7177306a, T7177306a<java.lang.Object>\n- compiler.err.warnings.and.werror\n1 error\n3 warnings\n");
        fixture("T7177306a.java",
                "\n\n\n\n\n\n\nimport java.util.List;\n\nclass T7177306a<A> {\n\n    public static void test(List l) {\n        T7177306a<Object> to = m(l);\n    }\n\n    public static <E> T7177306a<String> m(List<E> le) {\n        return null;\n    }\n}\n");
        checkCompile(true, "T7177306a.out", "-Werror", "-Xlint:unchecked", "-XDrawDiagnostics", "T7177306a.java");
    }
}
