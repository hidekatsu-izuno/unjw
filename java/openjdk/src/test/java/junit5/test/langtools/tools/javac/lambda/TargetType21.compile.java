// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType21.java
class Compile1e8a5900a1acTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType21.out",
                "TargetType21.java:28:9: compiler.err.ref.ambiguous: call, kindname.method, call(TargetType21.SAM2), TargetType21, kindname.method, <R,A>call(TargetType21.SAM3<R,A>), TargetType21\nTargetType21.java:32:9: compiler.err.ref.ambiguous: call, kindname.method, call(TargetType21.SAM1), TargetType21, kindname.method, <R,A>call(TargetType21.SAM3<R,A>), TargetType21\nTargetType21.java:32:13: compiler.err.cant.apply.symbol: kindname.method, call, TargetType21.SAM1, @14, kindname.class, TargetType21, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.inconvertible.types: java.lang.Object, java.lang.String)))\nTargetType21.java:33:9: compiler.err.ref.ambiguous: call, kindname.method, call(TargetType21.SAM1), TargetType21, kindname.method, <R,A>call(TargetType21.SAM3<R,A>), TargetType21\n4 errors\n");
        fixture("TargetType21.java",
                "\n\n\n\n\n\n\n\n\nclass TargetType21 {\n    interface SAM1 {\n        String m1(Integer n) throws Exception;\n    }\n\n    interface SAM2 {\n        void m2(Integer n);\n    }\n\n    interface SAM3<R,A> {\n        R m3(A n);\n    }\n\n    void call(SAM1 sam) { }\n    void call(SAM2 sam) { }\n    <R,A> void call(SAM3<R,A> sam) { }\n\n    void test() {\n        call(x -> { throw new Exception(); }); //ambiguous\n        call((Integer x) -> { System.out.println(\"\"); }); //ok (only one is void)\n        call((Integer x) -> { return (Object) null; }); //ok (only one returns Object)\n        call(x -> { System.out.println(\"\"); }); //ambiguous\n        call(x -> { return (Object) null; }); //ambiguous\n        call(x -> { return null; }); //ambiguous\n    }\n}\n");
        checkCompile(true, "TargetType21.out", "-XDrawDiagnostics", "TargetType21.java");
    }
}
