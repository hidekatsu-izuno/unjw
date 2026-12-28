// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6245699/T6245699b.java
class Compilea95da4746417Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6245699");
        fixture("T6245699b.out",
                "T6245699b.java:23:23: compiler.err.override.meth: (compiler.misc.cant.override: doIt(), T6245699b.Bar, doIt(), T6245699b.Foo), final\n1 error\n");
        fixture("T6245699b.java",
                "\n\n\n\n\n\n\npublic class T6245699b {\n    public static void meth() {\n        IBar b = new Bar();\n        String x = b.doIt();\n    }\n\n    static class Foo<T> {\n        public final T doIt() { return null; }\n    }\n\n    static interface IBar {\n        String doIt();\n    }\n\n    static class Bar extends Foo<String> implements IBar {\n        public String doIt() { // assert that a final method can't be overridden\n            return null;\n        }\n    }\n}\n");
        checkCompile(true, "T6245699b.out", "-XDrawDiagnostics", "T6245699b.java");
    }
}
