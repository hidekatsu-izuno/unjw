// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T6404756.java
class Compiledf723d252511Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T6404756.out",
                "T6404756.java:10:28: compiler.warn.deprecated.annotation.has.no.effect: kindname.variable\nT6404756.java:10:34: compiler.warn.has.been.deprecated: foo, Foo\n- compiler.err.warnings.and.werror\n1 error\n2 warnings\n");
        fixture("T6404756.java",
                "\n\n\n\n\n\n\npublic class T6404756 {\n    public void foo(Foo f) {\n        @Deprecated String s1 = f.foo;\n    }\n\n}\n\nclass Foo {\n    @Deprecated String foo;\n}\n");
        checkCompile(true, "T6404756.out", "-XDrawDiagnostics", "-Werror", "-Xlint:deprecation", "T6404756.java");
    }
}
