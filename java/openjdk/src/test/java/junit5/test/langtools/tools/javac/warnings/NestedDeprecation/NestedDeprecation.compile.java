// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/NestedDeprecation/NestedDeprecation.java
class Compile93e253c18ca3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings/NestedDeprecation");
        fixture("NestedDeprecation.out",
                "NestedDeprecation.java:14:9: compiler.warn.has.been.deprecated: p.Dep2, p\nNestedDeprecation.java:15:9: compiler.warn.has.been.deprecated: p.Dep2, p\nNestedDeprecation.java:19:5: compiler.warn.has.been.deprecated: p.Dep1.A, p.Dep1\nNestedDeprecation.java:20:5: compiler.warn.has.been.deprecated: p.Dep2, p\nNestedDeprecation.java:21:5: compiler.warn.has.been.deprecated: p.Dep1.B, p.Dep1\nNestedDeprecation.java:23:5: compiler.warn.has.been.deprecated: p.Dep2.D, p.Dep2\nNestedDeprecation.java:26:9: compiler.warn.has.been.deprecated: method(), p.Dep1\nNestedDeprecation.java:27:20: compiler.warn.has.been.deprecated: field, p.Dep1\n8 warnings\n");
        fixture("NestedDeprecation.java",
                "\n\n\n\n\n\n\npackage p;\n\nimport p.Dep1.A;\nimport static p.Dep1.B;\nimport static p.Dep1.method;\nimport static p.Dep1.field;\nimport p.Dep2.C;\nimport p.Dep2.D;\n\nclass NestedDeprecation {\n    Dep1 f1;\n    A f2;\n    Dep2 f3;\n    B f4;\n    C f5;\n    D f6;\n\n    static {\n        method();\n        String f = field;\n    }\n}\n");
        fixture("p/Dep1.java", "package p;\n\nclass Dep1 {\n    @Deprecated\n    static class A { }\n    @Deprecated\n    static class B { }\n    @Deprecated\n    static void method() { }\n    @Deprecated\n    static String field;\n}\n");
        fixture("p/Dep2.java", "package p;\n\n@Deprecated\nclass Dep2 {\n    class C { }\n    @Deprecated\n    class D { }\n}\n");
        checkCompile(false, null, "-proc:none", "p/Dep1.java", "p/Dep2.java");
        checkCompile(false, "NestedDeprecation.out", "-Xlint:deprecation", "-XDrawDiagnostics", "NestedDeprecation.java");
    }
}
