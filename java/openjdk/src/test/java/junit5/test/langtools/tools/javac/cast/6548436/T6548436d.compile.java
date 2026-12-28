// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/6548436/T6548436d.java
class Compile07d91f8346b9Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast/6548436");
        fixture("T6548436d.out",
                "T6548436d.java:15:35: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: T6548436d.Base<compiler.misc.type.captureof: 1, ? extends java.lang.Double>, T6548436d.Base<java.lang.Integer>)\n1 error\n");
        fixture("T6548436d.java",
                "\n\n\n\n\n\n\n\n\npublic class T6548436d {\n\n    static class Base<E extends Comparable<E>> {}\n\n    static void test(Base<? extends Double> je) {\n        Object o = (Base<Integer>)je;\n    }\n}\n");
        checkCompile(true, "T6548436d.out", "-XDrawDiagnostics", "T6548436d.java");
    }
}
