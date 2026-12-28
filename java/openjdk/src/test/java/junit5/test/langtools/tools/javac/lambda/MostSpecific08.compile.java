// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MostSpecific08.java
class Compilecf9ac55659f1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MostSpecific08.out",
                "MostSpecific08.java:36:26: compiler.err.ref.ambiguous: apply, kindname.method, apply(MostSpecific08.PrimitiveFunction), MostSpecific08.Tester, kindname.method, <Z>apply(MostSpecific08.ReferenceFunction<Z>), MostSpecific08.Tester\nMostSpecific08.java:38:41: compiler.err.ref.ambiguous: apply, kindname.method, apply(MostSpecific08.PrimitiveFunction), MostSpecific08.Tester, kindname.method, <Z>apply(MostSpecific08.ReferenceFunction<Z>), MostSpecific08.Tester\nMostSpecific08.java:38:47: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: MostSpecific08.IntResult, MostSpecific08.ReferenceResult<java.lang.Integer>)\n3 errors\n");
        fixture("MostSpecific08.java",
                "\n\n\n\n\n\nclass MostSpecific08 {\n\n    static class C {\n        int getInt() { return -1; }\n        Integer getInteger() { return -1; }\n    }\n\n    interface IntResult { }\n    interface ReferenceResult<X> { }\n\n    interface PrimitiveFunction {\n        int f(C c);\n    }\n\n    interface ReferenceFunction<X> {\n        X f(C c);\n    }\n\n    interface Tester {\n        IntResult apply(PrimitiveFunction p);\n        <Z> ReferenceResult<Z> apply(ReferenceFunction<Z> p);\n    }\n\n    void testMref(Tester t) {\n        IntResult pr = t.apply(C::getInt); //ok - unoverloaded mref\n        ReferenceResult<Integer> rr = t.apply(C::getInteger); //ok - unoverloaded mref\n    }\n\n    void testLambda(Tester t) {\n        IntResult pr1 = t.apply(c->c.getInt()); //ambiguous - implicit\n        IntResult pr2 = t.apply((C c)->c.getInt()); //ok\n        ReferenceResult<Integer> rr1 = t.apply(c->c.getInteger()); //ambiguous - implicit\n        ReferenceResult<Integer> rr2 = t.apply((C c)->c.getInteger()); //ok\n    }\n}\n");
        checkCompile(true, "MostSpecific08.out", "-XDrawDiagnostics", "MostSpecific08.java");
    }
}
