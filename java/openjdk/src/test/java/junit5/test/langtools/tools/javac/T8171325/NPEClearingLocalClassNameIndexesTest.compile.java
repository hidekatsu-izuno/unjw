// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8171325/NPEClearingLocalClassNameIndexesTest.java
class Compilefc08ac323afdTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8171325");
        fixture("NPEClearingLocalClassNameIndexesTest.out",
                "NPEClearingLocalClassNameIndexesTest.java:18:9: compiler.err.cant.apply.symbol: kindname.method, f, java.util.List<A>, java.lang.String, kindname.class, NPEClearingLocalClassNameIndexesTest, (compiler.misc.incompatible.bounds: C, (compiler.misc.upper.bounds: java.lang.Object,java.util.List<A>), (compiler.misc.lower.bounds: java.lang.String))\nNPEClearingLocalClassNameIndexesTest.java:18:42: compiler.err.cant.resolve.location: kindname.class, NoSuch, , , (compiler.misc.location: kindname.class, NPEClearingLocalClassNameIndexesTest, null)\nNPEClearingLocalClassNameIndexesTest.java:19:9: compiler.err.cant.apply.symbol: kindname.method, f, java.util.List<A>, java.lang.String, kindname.class, NPEClearingLocalClassNameIndexesTest, (compiler.misc.incompatible.bounds: C, (compiler.misc.upper.bounds: java.lang.Object,java.util.List<A>), (compiler.misc.lower.bounds: java.lang.String))\nNPEClearingLocalClassNameIndexesTest.java:19:42: compiler.err.cant.resolve.location: kindname.class, NoSuch, , , (compiler.misc.location: kindname.class, NPEClearingLocalClassNameIndexesTest, null)\nNPEClearingLocalClassNameIndexesTest.java:19:49: compiler.err.type.found.req: int, (compiler.misc.type.req.ref)\n5 errors\n");
        fixture("NPEClearingLocalClassNameIndexesTest.java",
                "\n\n\n\n\n\n\nimport java.util.List;\nimport java.util.function.Function;\nimport java.util.function.Supplier;\n\npublic class NPEClearingLocalClassNameIndexesTest {\n    <A> void f(List<A> t) {}\n    <B, C> C g(C u, Function<B, C> v) { return null; }\n    <D> D g(Supplier<D> w) { return null; }\n\n    public void test() {\n        f(g((String) null, task -> g(new NoSuch() {})));\n        f(g((String) null, task -> g(new NoSuch<int>() {})));\n    }\n}\n");
        checkCompile(true, "NPEClearingLocalClassNameIndexesTest.out", "-XDrawDiagnostics", "NPEClearingLocalClassNameIndexesTest.java");
    }
}
