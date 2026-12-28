// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/8062977/T8062977.java
class Compileb7eb27a6d694Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/8062977");
        fixture("T8062977.out",
                "T8062977.java:15:31: compiler.err.prob.found.req: (compiler.misc.infer.no.conforming.assignment.exists: T,B, (compiler.misc.inconvertible.types: java.lang.Class<java.lang.Iterable<?>>, java.lang.Class<java.lang.Object>))\nT8062977.java:21:29: compiler.err.prob.found.req: (compiler.misc.infer.no.conforming.assignment.exists: T,B, (compiler.misc.inconvertible.types: java.lang.Class<java.lang.Iterable<?>[]>, java.lang.Class<java.lang.Object>))\nT8062977.java:26:31: compiler.err.prob.found.req: (compiler.misc.infer.no.conforming.assignment.exists: T,B, (compiler.misc.inconvertible.types: java.lang.Class<java.lang.Iterable<?>[][]>, java.lang.Class<java.lang.Object>))\nT8062977.java:27:29: compiler.err.prob.found.req: (compiler.misc.infer.no.conforming.assignment.exists: T,B, (compiler.misc.inconvertible.types: java.lang.Class<java.lang.Iterable<?>[][]>, java.lang.Class<java.lang.Object>))\n4 errors\n");
        fixture("T8062977.java",
                "\n\n\n\n\n\n\n\nimport java.util.List;\n\nclass T8062977 {\n    <T extends B, B> T m(Class<B> cb) { return null; }\n\n    void test1(Class<Iterable<?>> cb) {\n        List<Integer>[] r1 = m(cb); //fail\n        List<Integer> r2 = m(cb); //ok\n    }\n\n    void test2(Class<Iterable<?>[]> cb) {\n        List<Integer>[] r1 = m(cb); //ok\n        List<Integer> r2 = m(cb); //fail\n    }\n\n    void test3(Class<Iterable<?>[][]> cb) {\n        List<Integer>[][] r1 = m(cb); //ok\n        List<Integer>[] r2 = m(cb); //fail\n        List<Integer> r3 = m(cb); //fail\n    }\n}\n");
        checkCompile(true, "T8062977.out", "-XDrawDiagnostics", "T8062977.java");
    }
}
