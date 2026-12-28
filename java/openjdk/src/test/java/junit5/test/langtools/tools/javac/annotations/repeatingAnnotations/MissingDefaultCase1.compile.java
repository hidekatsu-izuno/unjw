// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/repeatingAnnotations/MissingDefaultCase1.java
class Compilebba296ee421aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/repeatingAnnotations");
        fixture("MissingDefaultCase1.out",
                "MissingDefaultCase1.java:19:1: compiler.err.duplicate.annotation.invalid.repeated: Foo\nMissingDefaultCase1.java:11:1: compiler.err.invalid.repeatable.annotation.elem.nondefault: FooContainer, other()\n2 errors\n");
        fixture("MissingDefaultCase1.java",
                "\n\n\n\n\n\n\n\nimport java.lang.annotation.Repeatable;\n\n@Repeatable(FooContainer.class)\n@interface Foo {}\n\n@interface FooContainer {\n    Foo[] value();\n    String other();  // missing default clause\n}\n\n@Foo @Foo\npublic class MissingDefaultCase1 {}\n");
        checkCompile(true, "MissingDefaultCase1.out", "-XDrawDiagnostics", "MissingDefaultCase1.java");
    }
}
