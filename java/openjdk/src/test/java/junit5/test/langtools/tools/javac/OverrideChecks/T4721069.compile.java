// OpenJDK 25 compiler fixture: test/langtools/tools/javac/OverrideChecks/T4721069.java
class Compile5dd3fc65c68fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/OverrideChecks");
        fixture("T4721069.out",
                "T4721069.java:11:11: compiler.err.override.meth: (compiler.misc.cant.override: getClass(), I, getClass(), java.lang.Object), final\n1 error\n");
        fixture("T4721069.java",
                "\n\n\n\n\n\n\n\n\ninterface I {\n    Class getClass(); // error: cannot overide final from Object\n    static class T {\n        static void f(I i) {\n            if (i == null) {\n                Integer x = Integer.valueOf(2);\n            } else {\n                I x = i;\n                x.getClass();\n            }\n        }\n        public static void meth() {\n            f(null);\n        }\n    }\n}\n");
        checkCompile(true, "T4721069.out", "-XDrawDiagnostics", "T4721069.java");
    }
}
