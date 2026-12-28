// OpenJDK 25 compiler fixture: test/langtools/tools/javac/overload/T4743490.java
class Compile809b44ffb29aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/overload");
        fixture("T4743490.out",
                "T4743490.java:21:18: compiler.err.ref.ambiguous: m, kindname.method, m(java.lang.String,java.lang.Object), T4743490.B, kindname.method, m(java.lang.Object,java.lang.String), T4743490.A\n1 error\n");
        fixture("T4743490.java",
                "\n\n\n\n\n\n\n\nclass T4743490 {\n    static class A {\n        public void m(Object o, String s) {}\n    }\n    interface B {\n        void m(String s, Object o);\n    }\n    static abstract class C extends A implements B {\n    }\n    static abstract class D extends C {\n        void foo() {\n            C c = null;\n            super.m(\"\", \"\"); // should be ambiguous.\n        }\n    }\n}\n");
        checkCompile(true, "T4743490.out", "-XDrawDiagnostics", "T4743490.java");
    }
}
