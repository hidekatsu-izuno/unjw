// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/8176534/T8176534.java
class Compilee64a3d356d0dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/8176534");
        fixture("T8176534.out",
                "T8176534.java:12:43: compiler.warn.unchecked.meth.invocation.applied: kindname.method, forEnumeration, java.util.Enumeration<T>, java.util.Enumeration, kindname.class, T8176534\nT8176534.java:12:44: compiler.warn.prob.found.req: (compiler.misc.unchecked.assign), java.util.Enumeration, java.util.Enumeration<T>\nT8176534.java:12:28: compiler.warn.unchecked.meth.invocation.applied: kindname.method, newArrayList, java.util.Iterator<? extends E>, java.util.Iterator, kindname.class, T8176534\nT8176534.java:12:28: compiler.warn.prob.found.req: (compiler.misc.unchecked.assign), java.util.ArrayList, java.util.List<java.lang.String>\n- compiler.err.warnings.and.werror\n1 error\n4 warnings\n");
        fixture("T8176534.java",
                "\n\n\n\n\n\n\nimport java.util.*;\n\nabstract class T8176534 {\n    List<String> f(Enumeration e) {\n        return newArrayList(forEnumeration(e));\n    }\n\n    abstract <T> Iterator<T> forEnumeration(Enumeration<T> e);\n    abstract <E> ArrayList<E> newArrayList(Iterator<? extends E> xs);\n    abstract <E> ArrayList<E> newArrayList(Iterable<? extends E> xs);\n}\n");
        checkCompile(true, "T8176534.out", "-Werror", "-Xlint:unchecked", "-XDrawDiagnostics", "T8176534.java");
    }
}
