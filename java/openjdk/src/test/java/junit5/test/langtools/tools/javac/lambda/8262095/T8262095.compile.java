// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/8262095/T8262095.java
class Compile65825679e75bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/8262095");
        fixture("T8262095.out",
                "T8262095.java:17:42: compiler.err.prob.found.req: (compiler.misc.infer.no.conforming.assignment.exists: U, (compiler.misc.inconvertible.types: java.util.function.Function<java.util.Map.Entry<java.lang.Long,java.util.List<java.lang.String>>,java.lang.Integer>, java.util.function.Function<? super java.util.Map.Entry<K,java.lang.Object>,? extends java.lang.Integer>))\n1 error\n");
        fixture("T8262095.java",
                "\n\n\n\n\n\n\nimport java.util.List;\nimport java.util.Map;\nimport java.util.Map.Entry;\nimport java.util.stream.Stream;\n\nclass T8262095 {\n\n    void f(Stream<Entry<Long, List<String>>> stream) {\n        stream.sorted(Entry.comparingByKey()\n                           .thenComparing((Map.Entry<Long, List<String>> e) -> e.getValue().hashCode()))\n              .count();\n    }\n}\n");
        checkCompile(true, "T8262095.out", "-XDrawDiagnostics", "T8262095.java");
    }
}
