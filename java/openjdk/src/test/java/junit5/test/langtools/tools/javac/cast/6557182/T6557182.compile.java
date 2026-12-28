// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/6557182/T6557182.java
class Compilec30e08b0d336Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast/6557182");
        fixture("T6557182.out",
                "T6557182.java:12:56: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: T, java.lang.Comparable<java.lang.Integer>)\nT6557182.java:16:56: compiler.warn.prob.found.req: (compiler.misc.unchecked.cast.to.type), T, java.lang.Comparable<java.lang.Integer>\n1 error\n1 warning\n");
        fixture("T6557182.java",
                "\n\n\n\n\n\n\n\nclass T6557182 {\n\n    <T extends Number & Comparable<String>> void test1(T t) {\n        Comparable<Integer> ci = (Comparable<Integer>) t;\n    }\n\n    <T extends Number & Comparable<? extends Number>> void test2(T t) {\n        Comparable<Integer> ci = (Comparable<Integer>) t;\n    }\n}\n");
        checkCompile(true, "T6557182.out", "-XDrawDiagnostics", "-Xlint:unchecked", "T6557182.java");
    }
}
