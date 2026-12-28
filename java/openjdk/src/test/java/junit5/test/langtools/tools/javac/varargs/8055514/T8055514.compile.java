// OpenJDK 25 compiler fixture: test/langtools/tools/javac/varargs/8055514/T8055514.java
class Compile1562f778b3d6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/varargs/8055514");
        fixture("T8055514.out",
                "T8055514.java:21:9: compiler.err.non-static.cant.be.ref: kindname.method, m(int...)\nT8055514.java:22:9: compiler.err.non-static.cant.be.ref: kindname.method, m2(int...)\nT8055514.java:23:9: compiler.err.non-static.cant.be.ref: kindname.method, m3(int...)\nT8055514.java:24:9: compiler.err.non-static.cant.be.ref: kindname.method, m4(int,int,int)\n4 errors\n");
        fixture("T8055514.java",
                "\n\n\n\n\n\nclass T8055514 {\n    void m(int... args) { }\n\n    void m2(int... args) { }\n    static void m2(String s) { }\n\n    void m3(int... args) { }\n    static void m3(String s) { }\n    static void m3(Runnable r) { }\n\n    void m4(int... args) { }\n    void m4(int i1, int i2, int i3) { }\n\n    static void test() {\n        m(1,2,3); //only one candidate (varargs) - varargs error wins\n        m2(1,2,3); //two candidates - only one applicable (varargs) - varargs error wins\n        m3(1,2,3); //three candidates - only one applicable (varargs) - varargs error wins\n        m4(1,2,3); //two candidates - both applicable - basic error wins\n    }\n}\n");
        checkCompile(true, "T8055514.out", "-Xlint:varargs", "-Werror", "-XDrawDiagnostics", "T8055514.java");
    }
}
