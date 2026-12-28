// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/EagerReturnTypeResolution/PrimitiveTypeBoxingTest.java
class Compilee34a7a2a0949Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/EagerReturnTypeResolution");
        fixture("PrimitiveTypeBoxingTest.out",
                "PrimitiveTypeBoxingTest.java:19:9: compiler.err.cant.apply.symbol: kindname.method, m1, PrimitiveTypeBoxingTest.F<Z>,Z, @12,int, kindname.class, PrimitiveTypeBoxingTest, (compiler.misc.incompatible.bounds: Z, (compiler.misc.upper.bounds: java.lang.Long,java.lang.Object), (compiler.misc.lower.bounds: java.lang.Integer))\nPrimitiveTypeBoxingTest.java:20:9: compiler.err.cant.apply.symbol: kindname.method, m2, Z,PrimitiveTypeBoxingTest.F<Z>, int,@16, kindname.class, PrimitiveTypeBoxingTest, (compiler.misc.incompatible.bounds: Z, (compiler.misc.upper.bounds: java.lang.Long,java.lang.Object), (compiler.misc.lower.bounds: java.lang.Integer))\n2 errors\n");
        fixture("PrimitiveTypeBoxingTest.java",
                "\n\n\n\n\n\n\npublic class PrimitiveTypeBoxingTest {\n\n    static void foo(long arg) {}\n    static void bar(int arg) {}\n\n    interface F<X> { void get(X arg); }\n\n    <Z> void m1(F<Z> f, Z arg) {}\n    <Z> void m2(Z arg, F<Z> f) {}\n\n    void test() {\n        m1(PrimitiveTypeBoxingTest::foo, 23); // expected: error\n        m2(23, PrimitiveTypeBoxingTest::foo); // expected: error\n\n        m1(PrimitiveTypeBoxingTest::bar, 23); // expected: success\n        m2(23, PrimitiveTypeBoxingTest::bar); // expected: success\n    }\n}\n");
        checkCompile(true, "PrimitiveTypeBoxingTest.out", "-XDrawDiagnostics", "PrimitiveTypeBoxingTest.java");
    }
}
