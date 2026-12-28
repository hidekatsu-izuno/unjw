// OpenJDK 25 compiler fixture: test/langtools/tools/javac/analyzer/StuckLambdas.java
class Compilea76716468eb0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/analyzer");
        fixture("StuckLambdas.out",
                "StuckLambdas.java:27:20: compiler.warn.local.redundant.type\nStuckLambdas.java:30:64: compiler.warn.local.redundant.type\n2 warnings\n");
        fixture("StuckLambdas.java",
                "\n\n\n\n\n\n\nimport java.util.Map;\nimport java.util.concurrent.ExecutorService;\nimport java.util.function.*;\nimport java.util.stream.*;\n\nabstract class X {\n    public interface N<K, V> {\n        Stream<V> getValues();\n    }\n\n    abstract <K, V> N<K, V> c();\n\n    abstract <T, K, V, M extends N<K, V>> Collector<T, ?, M> f(\n            Function<? super T, ? extends K> k,\n            Function<? super T, ? extends Stream<? extends V>> v,\n            Supplier<M> multimapSupplier);\n\n    void m(Map<String, N<?, ?>> c, ExecutorService s) {\n        s.submit(() -> {\n            String s1 = \"\";\n            return c.entrySet()\n                    .parallelStream()\n                    .collect(f(Map.Entry::getKey, e -> {String s2 = \"\"; return e.getValue().getValues();}, this::c));\n        });\n    }\n}\n\n");
        checkCompile(false, "StuckLambdas.out", "-XDfind=local", "-XDrawDiagnostics", "StuckLambdas.java");
    }
}
