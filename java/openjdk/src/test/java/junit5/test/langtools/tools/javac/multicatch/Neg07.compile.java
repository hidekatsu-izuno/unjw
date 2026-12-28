// OpenJDK 25 compiler fixture: test/langtools/tools/javac/multicatch/Neg07.java
class Compile424c210b3375Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/multicatch");
        fixture("Neg07.out",
                "Neg07.java:14:56: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.Class<compiler.misc.type.captureof: 1, ? extends Neg07.ParentException>, java.lang.Class<? extends Neg07.HasFoo>)\n1 error\n");
        fixture("Neg07.java",
                "\n\n\n\n\n\n\n\npublic class Neg07 {\n    private static void test(int i) {\n        try {\n            thrower(i);\n        } catch (SonException | DaughterException e) {\n            Class<? extends HasFoo> clazz2 = e.getClass(); // Rejected!\n            HasFoo m = e;\n            e.foo();\n        }\n    }\n\n    private static interface HasFoo {\n        void foo();\n    }\n\n    static void thrower(int i) throws SonException, DaughterException {\n        if (i == 0)\n            throw new SonException();\n        else\n            throw new DaughterException();\n    }\n\n    private static class ParentException extends RuntimeException {}\n\n    private static class SonException\n        extends ParentException\n        implements HasFoo {\n\n        public void foo() {\n            System.out.println(\"SonException.foo\");\n        }\n    }\n\n    private static class DaughterException\n        extends ParentException\n        implements HasFoo {\n\n        public void foo() {\n            System.out.println(\"DaughterException.foo\");\n        }\n    }\n}\n");
        checkCompile(true, "Neg07.out", "-XDrawDiagnostics", "Neg07.java");
    }
}
