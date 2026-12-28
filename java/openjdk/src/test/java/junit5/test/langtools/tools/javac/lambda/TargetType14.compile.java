// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType14.java
class Compile2ded51812a37Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType14.out",
                "TargetType14.java:20:29: compiler.err.prob.found.req: (compiler.misc.incompatible.bounds: X, (compiler.misc.eq.bounds: java.lang.Integer), (compiler.misc.lower.bounds: java.lang.String))\n1 error\n");
        fixture("TargetType14.java",
                "\n\n\n\n\n\n\n\n\nclass TargetType14 {\n\n    interface SAM<X> {\n        X m(int i, int j);\n    }\n\n    static void test() {\n        SAM<Integer> s1 = (i, j) -> i + j;\n        m((i, j) -> i + j);\n        SAM<Integer> s2 = m2((i, j) -> i + j); //ok\n        SAM<Integer> s3 = m2((i, j) -> \"\" + i + j); //no\n    }\n\n    static void m(SAM<Integer> s) { }\n    static <X> SAM<X> m2(SAM<X> s) { return null; }\n}\n");
        checkCompile(true, "TargetType14.out", "-XDrawDiagnostics", "TargetType14.java");
    }
}
