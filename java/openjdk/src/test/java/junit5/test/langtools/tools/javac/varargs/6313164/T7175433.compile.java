// OpenJDK 25 compiler fixture: test/langtools/tools/javac/varargs/6313164/T7175433.java
class Compile15a6004e29fcTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/varargs/6313164");
        fixture("T7175433.out",
                "T7175433.java:24:12: compiler.err.prob.found.req: (compiler.misc.inaccessible.varargs.type: Bar.Foo, kindname.class, T7175433)\n1 error\n");
        fixture("T7175433.java",
                "\n\n\n\n\n\n\nimport java.util.List;\n\nclass Bar {\n\n    private class Foo { }\n\n    <Z> List<Z> m(Object... o) { return null; }\n    <Z> List<Z> m(Foo... o) { return null; }\n\n    Foo getFoo() { return null; }\n}\n\npublic class T7175433 {\n\n    public static void meth() {\n        Bar b = new Bar();\n        b.m(b.getFoo());\n    }\n}\n");
        checkCompile(true, "T7175433.out", "-XDrawDiagnostics", "T7175433.java");
    }
}
