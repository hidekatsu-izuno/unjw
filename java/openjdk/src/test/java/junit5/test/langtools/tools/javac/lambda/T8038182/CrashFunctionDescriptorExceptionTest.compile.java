// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/T8038182/CrashFunctionDescriptorExceptionTest.java
class Compile827635c32a77Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/T8038182");
        fixture("CrashFunctionDescriptorExceptionTest.out",
                "CrashFunctionDescriptorExceptionTest.java:12:13: compiler.err.prob.found.req: (compiler.misc.no.suitable.functional.intf.inst: CrashFunctionDescriptorExceptionTest.I<CrashFunctionDescriptorExceptionTest.B>)\n1 error\n");
        fixture("CrashFunctionDescriptorExceptionTest.java",
                "\n\n\n\n\n\n\nclass CrashFunctionDescriptorExceptionTest {\n\n    @SuppressWarnings(\"unchecked\")\n    void m () {\n        bar((B b) -> {});\n    }\n\n    <E extends A<E>> void bar(I<E> i) {}\n\n    class A<E> {}\n\n    class B<E> extends A<E> {}\n\n    interface I<E extends A<E>> {\n        void foo(E e);\n    }\n}\n");
        checkCompile(true, "CrashFunctionDescriptorExceptionTest.out", "-XDrawDiagnostics", "CrashFunctionDescriptorExceptionTest.java");
    }
}
