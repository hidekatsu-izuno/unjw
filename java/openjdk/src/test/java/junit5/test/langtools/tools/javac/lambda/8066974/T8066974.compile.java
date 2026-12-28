// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/8066974/T8066974.java
class Compileca9270b444a6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/8066974");
        fixture("T8066974.out",
                "T8066974.java:41:19: compiler.err.unreported.exception.need.to.catch.or.throw: java.lang.Exception\nT8066974.java:42:19: compiler.err.unreported.exception.need.to.catch.or.throw: java.lang.Exception\nT8066974.java:43:13: compiler.err.unreported.exception.need.to.catch.or.throw: java.lang.Exception\nT8066974.java:44:13: compiler.err.unreported.exception.need.to.catch.or.throw: java.lang.Exception\n4 errors\n");
        fixture("T8066974.java",
                "\n\n\n\n\n\nclass T8066974 {\n    static class Throwing<E extends Throwable> { }\n    static class RuntimeThrowing extends Throwing<RuntimeException> { }\n    static class CheckedThrowing extends Throwing<Exception> { }\n\n    interface Parameter {\n        <E extends Throwable> Object m(Throwing<E> tw) throws E;\n    }\n\n    interface Mapper<R> {\n        R m(Parameter p);\n    }\n\n    <Z> Z map(Mapper<Z> mz) { return null; }\n\n    <Z extends Throwable> Mapper<Throwing<Z>> mapper(Throwing<Z> tz) throws Z { return null; }\n\n    static class ThrowingMapper<X extends Throwable> implements Mapper<Throwing<X>> {\n        ThrowingMapper(Throwing<X> arg) throws X { }\n\n        @Override\n        public Throwing<X> m(Parameter p) {\n        return null;\n        }\n    }\n\n    void testRuntime(RuntimeThrowing rt) {\n        map(p->p.m(rt));\n        map(mapper(rt));\n        map(new ThrowingMapper<>(rt));\n        map(new ThrowingMapper<>(rt) {});\n    }\n\n    void testChecked(CheckedThrowing ct) {\n        map(p->p.m(ct));\n        map(mapper(ct));\n        map(new ThrowingMapper<>(ct));\n        map(new ThrowingMapper<>(ct) {});\n    }\n}\n");
        checkCompile(true, "T8066974.out", "-XDrawDiagnostics", "T8066974.java");
    }
}
