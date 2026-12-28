// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference67.java
class Compiled372265d16a2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference67.out",
                "MethodReference67.java:16:9: compiler.warn.raw.class.use: MethodReference67.Foo, MethodReference67.Foo<X>\nMethodReference67.java:16:19: compiler.warn.raw.class.use: java.util.List, java.util.List<E>\n- compiler.err.warnings.and.werror\n- compiler.note.unchecked.filename: MethodReference67.java\n- compiler.note.unchecked.recompile\n1 error\n2 warnings\n");
        fixture("MethodReference67.java",
                "\n\n\n\n\n\nimport java.util.*;\n\nclass MethodReference67 {\n    interface Foo<X> {\n        void m(List<X> lx, X x);\n    }\n\n    void test() {\n        Foo<String> fs1 = List::add; //no raw warnings here!\n        Foo fs2 = List::add;\n    }\n}\n");
        checkCompile(true, "MethodReference67.out", "-Werror", "-Xlint:rawtypes", "-XDrawDiagnostics", "MethodReference67.java");
    }
}
