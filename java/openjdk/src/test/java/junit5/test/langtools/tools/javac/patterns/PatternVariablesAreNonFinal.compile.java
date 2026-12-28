// OpenJDK 25 compiler fixture: test/langtools/tools/javac/patterns/PatternVariablesAreNonFinal.java
class Compile96e2ebbc4672Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/patterns");
        fixture("PatternVariablesAreNonFinal.out",
                "PatternVariablesAreNonFinal.java:15:40: compiler.err.cant.ref.non.effectively.final.var: s, (compiler.misc.inner.cls)\n1 error\n");
        fixture("PatternVariablesAreNonFinal.java",
                "\n\n\n\n\n\npublic class PatternVariablesAreNonFinal {\n    public static void meth() {\n        Object o = 32;\n        if (o instanceof String s) {\n            s = \"hello again\";\n            new Runnable() {\n                @Override\n                public void run() {\n                    System.err.println(s);\n                }\n            };\n        }\n        System.out.println(\"test complete\");\n    }\n}\n");
        checkCompile(true, "PatternVariablesAreNonFinal.out", "-XDrawDiagnostics", "PatternVariablesAreNonFinal.java");
    }
}
