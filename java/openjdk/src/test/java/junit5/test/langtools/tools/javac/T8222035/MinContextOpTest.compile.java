// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8222035/MinContextOpTest.java
class Compile6e8434aa6cf4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8222035");
        fixture("MinContextOpTest_A.out",
                "- compiler.warn.source.no.system.modules.path: 15, (compiler.misc.source.no.system.modules.path: 15)\nMinContextOpTest.java:16:25: compiler.err.mod.not.allowed.here: static\nMinContextOpTest.java:22:25: compiler.err.mod.not.allowed.here: static\nMinContextOpTest.java:28:34: compiler.err.prob.found.req: (compiler.misc.infer.no.conforming.assignment.exists: T,K,V,E, (compiler.misc.inconvertible.types: java.util.function.Function<MinContextOpTest.A.T,MinContextOpTest.A.T>, java.util.function.Function<? super MinContextOpTest.A.T,? extends MinContextOpTest.A.T<?>>))\n3 errors\n1 warning\n");
        fixture("MinContextOpTest.java",
                "\n\n\n\n\n\n\n\nimport java.util.Map;\nimport java.util.function.Function;\nimport java.util.stream.Collector;\nimport java.util.stream.Stream;\n\npublic class MinContextOpTest {\n    abstract class A {\n        abstract static class T<K> {\n            abstract String f();\n        }\n\n        abstract <E> Function<E, E> id();\n\n        abstract static class ImmutableMap<K, V> implements Map<K, V> {}\n\n        abstract <T, K, V> Collector<T, ?, ImmutableMap<K, V>> toImmutableMap(\n                Function<? super T, ? extends K> k, Function<? super T, ? extends V> v);\n\n        ImmutableMap<String, T<?>> test(Stream<T> stream) {\n            return stream.collect(toImmutableMap(T::f, id()));\n        }\n    }\n}\n");
        fixture("MinContextOpTest_B.out",
                "MinContextOpTest.java:28:34: compiler.err.prob.found.req: (compiler.misc.infer.no.conforming.assignment.exists: T,K,V,E, (compiler.misc.inconvertible.types: java.util.function.Function<MinContextOpTest.A.T,MinContextOpTest.A.T>, java.util.function.Function<? super MinContextOpTest.A.T,? extends MinContextOpTest.A.T<?>>))\n1 error\n");
        checkCompile(true, "MinContextOpTest_A.out", "-XDrawDiagnostics", "-source", "15", "MinContextOpTest.java");
        checkCompile(true, "MinContextOpTest_B.out", "-XDrawDiagnostics", "MinContextOpTest.java");
    }
}
