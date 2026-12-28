// OpenJDK 25 compiler fixture: test/langtools/tools/javac/BreakAcrossClass.java
class Compile45b270ae9d87Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("BreakAcrossClass.out",
                "BreakAcrossClass.java:16:33: compiler.err.undef.label: M\n1 error\n");
        fixture("BreakAcrossClass.java",
                "\n\n\n\n\n\n\n\n\nclass BreakAcrossClass {\n     public static void meth() {\n        final int i = 6;\n    M:  {\n            class A {\n                {\n                    if (i != 5) break M;\n                }\n            }\n            System.out.println(\"failed : \" + i);\n        }\n        System.out.println(\"passed : \" + i);\n    }\n}\n");
        checkCompile(true, "BreakAcrossClass.out", "-XDrawDiagnostics", "BreakAcrossClass.java");
    }
}
