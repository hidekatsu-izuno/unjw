// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/methodReferenceExecution/MethodReferenceTestVarHandle_neg.java
class Compile78a4a487811cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/methodReferenceExecution");
        fixture("MethodReferenceTestVarHandle_neg.out",
                "MethodReferenceTestVarHandle_neg.java:20:18: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.mref: (compiler.misc.inconvertible.types: void, int))\n1 error");
        fixture("MethodReferenceTestVarHandle_neg.java",
                "\n\n\n\n\n\nimport java.lang.invoke.*;\nimport java.util.*;\n\npublic class MethodReferenceTestVarHandle_neg {\n\n  interface Setter {\n      int apply(int[] arr, int idx, int val);\n  }\n\n  public static void meth() {\n      VarHandle vh = MethodHandles.arrayElementVarHandle(int[].class);\n\n      // Return type of Setter::apply does not match return type of VarHandle::set\n      Setter f = vh::set;\n  }\n}\n");
        checkCompile(true, "MethodReferenceTestVarHandle_neg.out", "-XDrawDiagnostics", "MethodReferenceTestVarHandle_neg.java");
    }
}
