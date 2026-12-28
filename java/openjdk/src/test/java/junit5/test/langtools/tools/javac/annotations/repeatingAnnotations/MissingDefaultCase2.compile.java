// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/repeatingAnnotations/MissingDefaultCase2.java
class Compile6b7479f8e695Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/repeatingAnnotations");
        fixture("MissingDefaultCase2.out",
                "MissingDefaultCase2.java:19:1: compiler.err.duplicate.annotation.invalid.repeated: Foo\nMissingDefaultCase2.java:11:1: compiler.err.invalid.repeatable.annotation.elem.nondefault: FooContainer, other()\n2 errors\n");
        fixture("MissingDefaultCase2.java",
                "\n\n\n\n\n\n\n\nimport java.lang.annotation.Repeatable;\n\n@Repeatable(FooContainer.class)\n@interface Foo {}\n\n@interface FooContainer {\n    Foo[] value();\n    Foo other();  // missing default clause and return type is an annotation\n}\n\n@Foo @Foo\npublic class MissingDefaultCase2 {}\n");
        checkCompile(true, "MissingDefaultCase2.out", "-XDrawDiagnostics", "MissingDefaultCase2.java");
    }
}
