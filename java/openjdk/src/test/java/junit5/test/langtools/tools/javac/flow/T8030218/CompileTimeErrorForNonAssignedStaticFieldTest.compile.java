// OpenJDK 25 compiler fixture: test/langtools/tools/javac/flow/T8030218/CompileTimeErrorForNonAssignedStaticFieldTest.java
class Compilecc44a7db26f8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/flow/T8030218");
        fixture("CompileTimeErrorForNonAssignedStaticFieldTest.out",
                "CompileTimeErrorForNonAssignedStaticFieldTest.java:9:30: compiler.err.var.might.not.have.been.initialized: i\n1 error\n");
        fixture("CompileTimeErrorForNonAssignedStaticFieldTest.java",
                "\n\n\n\n\n\n\npublic class CompileTimeErrorForNonAssignedStaticFieldTest {\n    private final static int i;\n\n    public CompileTimeErrorForNonAssignedStaticFieldTest()\n            throws InstantiationException {\n        throw new InstantiationException(\"Can't instantiate\");\n    }\n\n    static class Inner {\n        private final int j;\n        public Inner(int x)\n                throws InstantiationException {\n            if (x == 0) {\n                throw new InstantiationException(\"Can't instantiate\");\n            } else {\n                j = 1;\n            }\n            System.out.println(j);\n        }\n    }\n\n}\n");
        checkCompile(true, "CompileTimeErrorForNonAssignedStaticFieldTest.out", "-XDrawDiagnostics", "CompileTimeErrorForNonAssignedStaticFieldTest.java");
    }
}
