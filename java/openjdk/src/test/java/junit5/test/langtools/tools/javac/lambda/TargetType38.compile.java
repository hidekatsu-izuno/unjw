// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType38.java
class Compile248ea792bf11Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType38.out",
                "TargetType38.java:19:30: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.inconvertible.types: java.lang.Object, TargetType38.I))\nTargetType38.java:20:26: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.mref: (compiler.misc.inconvertible.types: java.lang.Object, TargetType38.I))\n2 errors\n");
        fixture("TargetType38.java",
                "\n\n\n\n\n\n\nclass TargetType38 {\n\n    interface I { }\n\n    interface SAM {\n        I m();\n    }\n\n    static Object m() { return null; }\n\n    void test() {\n        Object o1 = (SAM)()->new Object();\n        Object o2 = (SAM)TargetType38::m;\n    }\n}\n");
        checkCompile(true, "TargetType38.out", "-XDrawDiagnostics", "TargetType38.java");
    }
}
