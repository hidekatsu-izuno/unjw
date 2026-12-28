// OpenJDK 25 compiler fixture: test/langtools/tools/javac/boxing/T5082929.java
class Compile7870dba3807aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/boxing");
        fixture("T5082929.out",
                "T5082929.java:11:23: compiler.err.incomparable.types: java.lang.Float, java.lang.Integer\n1 error\n");
        fixture("T5082929.java",
                "\n\n\n\n\n\n\n\npublic class T5082929 {\n    void test(Float f, Integer i) {\n        boolean b = f == i;\n    }\n}\n");
        checkCompile(true, "T5082929.out", "-XDrawDiagnostics", "T5082929.java");
    }
}
