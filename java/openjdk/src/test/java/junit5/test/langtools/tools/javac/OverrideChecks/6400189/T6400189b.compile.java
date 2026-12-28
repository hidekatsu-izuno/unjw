// OpenJDK 25 compiler fixture: test/langtools/tools/javac/OverrideChecks/6400189/T6400189b.java
class Compilebb0e6414d5a1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/OverrideChecks/6400189");
        fixture("T6400189b.out",
                "T6400189b.java:24:24: compiler.warn.unchecked.call.mbr.of.raw.type: <T>m(T6400189b<T>), T6400189b.B\nT6400189b.java:24:24: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.Object, java.lang.Integer)\n1 error\n1 warning\n");
        fixture("T6400189b.java",
                "\n\n\n\n\n\n\n\nclass T6400189b<T> {\n\n    static class A {\n        <T> T m(T6400189b<T> x) {\n            return null;\n        }\n    }\n\n    static class B<T> extends A {\n        <T> T m(T6400189b<T> x) {\n            return null;\n        }\n    }\n\n    void test(B b) {\n        Integer i = b.m(new T6400189b<Integer>());\n    }\n}\n");
        checkCompile(true, "T6400189b.out", "T6400189b.java", "-Xlint:unchecked", "-XDrawDiagnostics");
    }
}
