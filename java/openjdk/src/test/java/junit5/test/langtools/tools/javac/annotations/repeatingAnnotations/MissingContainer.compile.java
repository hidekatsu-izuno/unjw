// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/repeatingAnnotations/MissingContainer.java
class Compile540c9669a262Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/repeatingAnnotations");
        fixture("MissingContainer.out",
                "MissingContainer.java:18:1: compiler.err.invalid.repeatable.annotation: Foo\nMissingContainer.java:18:6: compiler.err.invalid.repeatable.annotation: Foo\nMissingContainer.java:11:1: compiler.err.annotation.missing.default.value: java.lang.annotation.Repeatable, value\n3 errors\n");
        fixture("MissingContainer.java",
                "\n\n\n\n\n\n\n\nimport java.lang.annotation.Repeatable;\n\n@Repeatable\n@interface Foo {}\n\n@interface FooContainer {\n    Foo[] value();\n}\n\n@Foo @Foo\npublic class MissingContainer {}\n");
        checkCompile(true, "MissingContainer.out", "-XDrawDiagnostics", "MissingContainer.java");
    }
}
