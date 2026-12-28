// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6360970/T6360970.java
class Compile656f602ce978Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6360970");
        fixture("T6360970.out",
                "T6360970.java:24:14: compiler.err.ref.ambiguous: i, kindname.variable, i, T6360970.D, kindname.variable, i, T6360970.A\n1 error\n");
        fixture("T6360970.java",
                "\n\n\n\n\n\nclass T6360970 {\n    interface A {\n        int i = 1;\n    }\n\n    interface B {\n        int i = 2;\n    }\n\n    interface C extends A, B { }\n\n    static class D {\n        public static final int i = 0;\n    }\n\n    static class E extends D implements C { }\n\n    int i = E.i; //ambiguous\n}\n");
        checkCompile(true, "T6360970.out", "-XDrawDiagnostics", "T6360970.java");
    }
}
