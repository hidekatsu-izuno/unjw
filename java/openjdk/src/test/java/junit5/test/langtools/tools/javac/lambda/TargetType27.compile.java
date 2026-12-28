// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType27.java
class Compile1b6044a77d85Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType27.out",
                "TargetType27.java:18:10: compiler.err.prob.found.req: (compiler.misc.infer.no.conforming.assignment.exists: A,R, (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.not.a.functional.intf: java.lang.Object)))\n1 error\n");
        fixture("TargetType27.java",
                "\n\n\n\n\n\n\n\n\nclass TargetType27 {\n    interface F<X, Y>  {\n        Y f(X a);\n    }\n\n    <A, R> F<A, R> m(F<A, R>  f) { return null; }\n\n    void test() {\n        m((String s1) ->  (String s2) -> Integer.valueOf(1));\n    }\n}\n");
        checkCompile(true, "TargetType27.out", "-XDrawDiagnostics", "TargetType27.java");
        checkCompile(true, "TargetType27.out", "-XDrawDiagnostics", "TargetType27.java");
    }
}
