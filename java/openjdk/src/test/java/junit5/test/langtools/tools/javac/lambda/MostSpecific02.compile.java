// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MostSpecific02.java
class Compile5e17d2b3b731Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MostSpecific02.out",
                "MostSpecific02.java:23:9: compiler.err.ref.ambiguous: m, kindname.method, m(Test.IntMapper,Test.LongMapper), Test, kindname.method, m(Test.LongMapper,Test.IntMapper), Test\n1 error\n");
        fixture("MostSpecific02.java",
                "\n\n\n\n\n\n\n\nclass Test {\n\n    interface IntMapper {\n        int map();\n    }\n\n    interface LongMapper {\n        long map();\n    }\n\n    void m(IntMapper im, LongMapper s) { }\n    void m(LongMapper lm, IntMapper s) { }\n\n    void test() {\n        m(()->1, ()->1);\n    }\n}\n");
        checkCompile(true, "MostSpecific02.out", "-XDrawDiagnostics", "MostSpecific02.java");
    }
}
