// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8203338/CheckWellFormednessIntersectionTypesTest.java
class Compilec7f48507f6d3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8203338");
        fixture("CheckWellFormednessIntersectionTypesTest.out",
                "CheckWellFormednessIntersectionTypesTest.java:29:49: compiler.err.prob.found.req: (compiler.misc.no.suitable.functional.intf.inst: java.lang.Object&CheckWellFormednessIntersectionTypesTest.SAM<CheckWellFormednessIntersectionTypesTest.X1,java.lang.Object,CheckWellFormednessIntersectionTypesTest.X3>&CheckWellFormednessIntersectionTypesTest.I<java.lang.Object>)\n1 error\n");
        fixture("CheckWellFormednessIntersectionTypesTest.java",
                "\n\n\n\n\n\n\npublic class CheckWellFormednessIntersectionTypesTest {\n    class U1 {}\n    class U3 {}\n\n    class X1 extends U1 {}\n    class X3 extends U3 {}\n\n    interface SAM<P1 extends X1, P2 extends P1, P3 extends X3> {\n        P3 m(P1 p1, P2 p2);\n    }\n\n    interface I<T> {}\n\n    @SuppressWarnings(\"unchecked\")\n    class Tester {\n        public X3 foo(X1 x1, Object x2) { return new X3(); }\n        Object method(SAM<?, ?, ?> sam) {\n            return sam.m(null, null);\n        }\n\n        Object foo() {\n            return method((SAM<?, ?, ?> & I<?>) this::foo);\n        }\n    }\n}\n");
        checkCompile(true, "CheckWellFormednessIntersectionTypesTest.out", "-XDrawDiagnostics", "CheckWellFormednessIntersectionTypesTest.java");
    }
}
