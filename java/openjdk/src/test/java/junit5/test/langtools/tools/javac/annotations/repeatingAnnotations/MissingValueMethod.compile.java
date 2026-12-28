// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/repeatingAnnotations/MissingValueMethod.java
class Compile61c9d1a8d393Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/repeatingAnnotations");
        fixture("MissingValueMethod.out",
                "MissingValueMethod.java:18:1: compiler.err.invalid.repeatable.annotation.no.value: FooContainer\nMissingValueMethod.java:18:6: compiler.err.invalid.repeatable.annotation.no.value: FooContainer\nMissingValueMethod.java:11:1: compiler.err.invalid.repeatable.annotation.no.value: FooContainer\n3 errors\n");
        fixture("MissingValueMethod.java",
                "\n\n\n\n\n\n\n\nimport java.lang.annotation.Repeatable;\n\n@Repeatable(FooContainer.class)\n@interface Foo {}\n\n@interface FooContainer{\n    Foo[] values();  // wrong method name\n}\n\n@Foo @Foo\npublic class MissingValueMethod {}\n\n");
        checkCompile(true, "MissingValueMethod.out", "-XDrawDiagnostics", "MissingValueMethod.java");
    }
}
