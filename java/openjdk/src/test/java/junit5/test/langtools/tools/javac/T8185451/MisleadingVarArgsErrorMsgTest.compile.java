// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8185451/MisleadingVarArgsErrorMsgTest.java
class Compilee4d26b30eaa7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8185451");
        fixture("MisleadingVarArgsErrorMsgTest.out",
                "MisleadingVarArgsErrorMsgTest.java:19:16: compiler.err.cant.apply.symbol: kindname.method, f, int[], int, kindname.class, MisleadingVarArgsErrorMsgTest.B, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: int, int[]))\n1 error\n");
        fixture("MisleadingVarArgsErrorMsgTest.java",
                "\n\n\n\n\n\n\nclass MisleadingVarArgsErrorMsgTest {\n    class A {\n        void f(int... x) {}\n    }\n\n    class B extends A {\n        @Override\n        void f(int[] x) {}\n    }\n\n    {\n        new B().f(1);\n    }\n}\n");
        checkCompile(true, "MisleadingVarArgsErrorMsgTest.out", "-XDrawDiagnostics", "MisleadingVarArgsErrorMsgTest.java");
    }
}
