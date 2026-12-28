// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/PrimitiveVariant.java
class Compile428c33bd13e0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("PrimitiveVariant.out",
                "PrimitiveVariant.java:20:1: compiler.err.does.not.override.abstract: PrimitiveVariant.Main, m(), PrimitiveVariant.I\nPrimitiveVariant.java:21:18: compiler.err.override.incompatible.ret: (compiler.misc.cant.implement: m(), PrimitiveVariant.Main, m(), PrimitiveVariant.I), short, double\n2 errors\n");
        fixture("PrimitiveVariant.java",
                "\n\n\n\n\n\n\n\n\npackage PrimitiveVariant;\n\ninterface I {\n    double m();\n}\n\nabstract class J {\n    int m() { return 2; }\n}\n\nclass Main extends J implements I {\n    public short m() { return 1; }\n}\n");
        checkCompile(true, "PrimitiveVariant.out", "-XDrawDiagnostics", "PrimitiveVariant.java");
    }
}
