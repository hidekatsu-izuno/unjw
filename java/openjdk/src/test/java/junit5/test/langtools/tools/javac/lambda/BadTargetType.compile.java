// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/BadTargetType.java
class Compile109e551dac4eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("BadTargetType.out",
                "BadTargetType.java:16:24: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: java.lang.Object)\nBadTargetType.java:17:17: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: java.lang.Object)\nBadTargetType.java:20:9: compiler.err.cant.apply.symbol: kindname.method, m1, java.lang.Object, @12, kindname.class, BadTargetType, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.not.a.functional.intf: java.lang.Object))\nBadTargetType.java:21:9: compiler.err.cant.apply.symbol: kindname.method, m2, java.lang.Object, @12, kindname.class, BadTargetType, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.not.a.functional.intf: java.lang.Object))\n4 errors\n");
        fixture("BadTargetType.java",
                "\n\n\n\n\n\n\n\n\n\nclass BadTargetType {\n\n    static void m1(Object o) {}\n    void m2(Object o) {}\n\n    static Object l1 = (int pos)-> { };\n    Object l2 = (int pos)-> { };\n\n    {\n        m1((int pos)-> { });\n        m2((int pos)-> { });\n    }\n}\n");
        checkCompile(true, "BadTargetType.out", "-XDrawDiagnostics", "BadTargetType.java");
    }
}
