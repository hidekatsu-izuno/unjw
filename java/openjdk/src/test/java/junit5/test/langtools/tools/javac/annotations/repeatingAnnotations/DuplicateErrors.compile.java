// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/repeatingAnnotations/DuplicateErrors.java
class Compile45d542f1ef1bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/repeatingAnnotations");
        fixture("DuplicateErrors.out",
                "DuplicateErrors.java:11:1: compiler.err.duplicate.annotation.missing.container: Foo\nDuplicateErrors.java:12:1: compiler.err.duplicate.annotation.missing.container: Foo\n2 errors\n");
        fixture("DuplicateErrors.java",
                "\n\n\n\n\n\n\n@interface Foo {}\n\n@Foo\n@Foo\n@Foo\npublic class DuplicateErrors {\n}\n");
        checkCompile(true, "DuplicateErrors.out", "-XDrawDiagnostics", "DuplicateErrors.java");
    }
}
