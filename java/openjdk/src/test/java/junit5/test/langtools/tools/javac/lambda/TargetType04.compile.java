// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType04.java
class Compilefb5bc082ac87Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType04.out",
                "TargetType04.java:16:43: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.inconvertible.types: java.lang.Double, java.lang.Integer))\nTargetType04.java:17:43: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.inconvertible.types: java.lang.Integer, java.lang.Double))\n2 errors\n");
        fixture("TargetType04.java",
                "\n\n\n\n\n\n\n\nclass TargetType04 {\n\n    interface S<X extends Number, Y extends Number> {\n       Y m(X x);\n    }\n\n    S<Integer, Integer> s1 = i -> { return i; }; //ok\n    S<Double, Integer> s2 = i -> { return i; }; //no\n    S<Integer, Double> s3 = i -> { return i; }; //no\n}\n");
        checkCompile(true, "TargetType04.out", "-XDrawDiagnostics", "TargetType04.java");
    }
}
