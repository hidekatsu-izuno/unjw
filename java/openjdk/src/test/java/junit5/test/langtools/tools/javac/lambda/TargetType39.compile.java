// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType39.java
class Compilefaf28813a405Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType39.out",
                "TargetType39.java:19:13: compiler.err.prob.found.req: (compiler.misc.infer.no.conforming.assignment.exists: U,V, (compiler.misc.incompatible.type.in.conditional: (compiler.misc.inconvertible.types: TargetType39.SAM<java.lang.String,java.lang.Void>, TargetType39.SAM<java.lang.Object,V>)))\nTargetType39.java:20:13: compiler.err.prob.found.req: (compiler.misc.infer.no.conforming.assignment.exists: U,V, (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.incompatible.type.in.conditional: (compiler.misc.not.a.functional.intf: java.lang.Object))))\n2 errors\n");
        fixture("TargetType39.java",
                "\n\n\n\n\n\n\nclass TargetType39 {\n\n    interface I { }\n\n    interface SAM<A, R> {\n        R m(A a);\n    }\n\n    <U, V> void call(SAM<U, V> s) { }\n\n    void test(boolean cond, SAM<String, Void> ssv) {\n        call(cond ? x-> null : ssv);\n        call((String s)-> cond ? x-> null : ssv);\n    }\n}\n");
        checkCompile(true, "TargetType39.out", "-XDrawDiagnostics", "TargetType39.java");
    }
}
