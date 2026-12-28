// OpenJDK 25 compiler fixture: test/langtools/tools/javac/parser/SingleCommaAnnotationValueFail.java
class Compile88a3e56ba8d1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/parser");
        fixture("SingleCommaAnnotationValueFail.out",
                "SingleCommaAnnotationValueFail.java:11:12: compiler.err.annotation.missing.element.value\nSingleCommaAnnotationValueFail.java:11:14: compiler.err.class.method.or.field.expected\n2 errors\n");
        fixture("SingleCommaAnnotationValueFail.java",
                "\n\n\n\n\n\n\n\npublic class SingleCommaAnnotationValueFail {\n    // Non-example\n    @Foo({,0}) void a() { }\n}\n@interface Foo { int[] value(); }\n");
        checkCompile(true, "SingleCommaAnnotationValueFail.out", "-XDrawDiagnostics", "SingleCommaAnnotationValueFail.java");
    }
}
