// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/BadAccess03.java
class Compile20ae65470e9bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("BadAccess03.out",
                "BadAccess03.java:13:29: compiler.err.cant.ref.non.effectively.final.var: k, (compiler.misc.lambda)\n1 error\n");
        fixture("BadAccess03.java",
                "\n\n\n\n\n\n\n\nclass BadAccess03 {\n    void test() {\n        int k = 0;\n        int n = 2; //effectively final variable\n        Runnable r = ()-> { k = n; }; //error\n    }\n}\n");
        checkCompile(true, "BadAccess03.out", "-XDrawDiagnostics", "BadAccess03.java");
    }
}
