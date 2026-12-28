// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/BadLambdaPos.java
class Compile3ea4fcba95feTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("BadLambdaPos.out",
                "BadLambdaPos.java:18:14: compiler.err.unexpected.lambda\nBadLambdaPos.java:18:30: compiler.err.unexpected.lambda\nBadLambdaPos.java:19:14: compiler.err.unexpected.lambda\nBadLambdaPos.java:23:18: compiler.err.unexpected.lambda\nBadLambdaPos.java:23:34: compiler.err.unexpected.lambda\nBadLambdaPos.java:24:21: compiler.err.unexpected.lambda\nBadLambdaPos.java:28:22: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: java.lang.Object)\nBadLambdaPos.java:29:28: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: java.lang.Object)\n8 errors\n");
        fixture("BadLambdaPos.java",
                "\n\n\n\n\n\n\n\n\ninterface SAM {\n    void m(Integer x);\n}\n\nclass Test {\n    void test(Object x) {}\n\n    void test1() {\n        test((int x)-> { } + (int x)-> { } );\n        test((int x)-> { } instanceof Object );\n    }\n\n    void test2() {\n        int i2 = (int x)-> { } + (int x)-> { };\n        boolean b = (int x)-> { } instanceof Object;\n    }\n\n    void test3() {\n        test((Object)(int x)-> { });\n        Object o = (Object)(int x)-> { };\n    }\n}\n");
        checkCompile(true, "BadLambdaPos.out", "-XDrawDiagnostics", "BadLambdaPos.java");
    }
}
