// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MostSpecific01.java
class Compile67373549560bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MostSpecific01.out",
                "MostSpecific01.java:23:9: compiler.err.ref.ambiguous: m, kindname.method, m(Test.IntMapper,java.lang.String), Test, kindname.method, m(Test.LongMapper,java.lang.Integer), Test\n1 error\n");
        fixture("MostSpecific01.java",
                "\n\n\n\n\n\n\n\nclass Test {\n\n    interface IntMapper {\n        int map();\n    }\n\n    interface LongMapper {\n        long map();\n    }\n\n    void m(IntMapper im, String s) { }\n    void m(LongMapper lm, Integer s) { }\n\n    void test() {\n        m(()->1, null);\n    }\n}\n");
        checkCompile(true, "MostSpecific01.out", "-XDrawDiagnostics", "MostSpecific01.java");
    }
}
