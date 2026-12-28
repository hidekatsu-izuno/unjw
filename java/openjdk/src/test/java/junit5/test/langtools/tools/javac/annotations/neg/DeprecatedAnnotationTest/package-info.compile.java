// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/DeprecatedAnnotationTest/package-info.java
class Compile5d3ea1bd5f70Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg/DeprecatedAnnotationTest");
        fixture("DeprecatedAnnotationTest.out",
                "package-info.java:10:9: compiler.warn.deprecated.annotation.has.no.effect: kindname.package\n- compiler.err.warnings.and.werror\npackage-info.java:14:30: compiler.warn.deprecated.annotation.has.no.effect: kindname.variable\npackage-info.java:16:25: compiler.warn.deprecated.annotation.has.no.effect: kindname.variable\npackage-info.java:18:51: compiler.warn.deprecated.annotation.has.no.effect: kindname.variable\npackage-info.java:20:40: compiler.warn.deprecated.annotation.has.no.effect: kindname.variable\n1 error\n5 warnings\n");
        fixture("package-info.java",
                "\n\n\n\n\n\n\n\n@Deprecated\npackage p;\n\nclass DeprecatedAnnotationTest implements AutoCloseable {\n\n    void foo(@Deprecated int p) {\n\n        @Deprecated int l;\n\n        try (@Deprecated DeprecatedAnnotationTest r = new DeprecatedAnnotationTest()) {\n            // ...\n        } catch (@Deprecated Exception e) {\n\n        }\n    }\n\n    @Override\n    public void close() throws Exception {\n        @SuppressWarnings(\"deprecation\")  // verify that we are able to suppress.\n        @Deprecated int x;\n    }\n}\n");
        checkCompile(true, "DeprecatedAnnotationTest.out", "-Werror", "-Xlint:deprecation", "-XDrawDiagnostics", "package-info.java");
    }
}
