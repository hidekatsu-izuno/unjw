// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6711619/T6711619a.java
class Compile8534aad6171aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6711619");
        fixture("T6711619a.out",
                "T6711619a.java:40:14: compiler.err.cant.resolve.location.args: kindname.method, a, , , (compiler.misc.location.1: kindname.variable, t, T)\nT6711619a.java:41:14: compiler.err.cant.resolve.location.args: kindname.method, b, , , (compiler.misc.location.1: kindname.variable, t, T)\nT6711619a.java:46:19: compiler.err.report.access: a, private, T6711619a.A\nT6711619a.java:47:19: compiler.err.report.access: b, private, T6711619a.B\nT6711619a.java:48:19: compiler.err.report.access: a, private, T6711619a.A\nT6711619a.java:49:19: compiler.err.report.access: b, private, T6711619a.B\n6 errors\n");
        fixture("T6711619a.java",
                "\n\n\n\n\n\n\n\n\nclass T6711619a {\n\n    static class A {\n        private void a() {}\n        private A a;\n    }\n    static class B extends A {\n        private B b() {}\n        private B b;\n    }\n    static interface I{\n        void i();\n    }\n    static interface I1{\n        void i1();\n    }\n    static class E extends B implements I, I1{\n        public void i() {}\n        public void i1() {}\n    }\n    static class C<W extends B & I1, T extends W>{\n        T t;\n        W w;\n        C(W w, T t) {\n            this.w = w;\n            this.t = t;\n        }\n    }\n\n    static void testMemberMethods(C<? extends A, ? extends I> arg) {\n        arg.t.a();\n        arg.t.b();\n    }\n\n    static void testMemberFields(C<? extends A, ? extends I> arg) {\n        A ta; B tb;\n        ta = arg.t.a;\n        tb = arg.t.b;\n        ta = arg.w.a;\n        tb = arg.w.b;\n    }\n}\n");
        checkCompile(true, "T6711619a.out", "-XDrawDiagnostics", "T6711619a.java");
    }
}
