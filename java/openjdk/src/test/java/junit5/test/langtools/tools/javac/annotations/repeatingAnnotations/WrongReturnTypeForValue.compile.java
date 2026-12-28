// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/repeatingAnnotations/WrongReturnTypeForValue.java
class Compilec7a942f41e31Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/repeatingAnnotations");
        fixture("WrongReturnTypeForValue.out",
                "WrongReturnTypeForValue.java:20:1: compiler.err.invalid.repeatable.annotation.value.return: FooContainer, Foo, Foo[]\nWrongReturnTypeForValue.java:20:6: compiler.err.invalid.repeatable.annotation.value.return: FooContainer, Foo, Foo[]\nWrongReturnTypeForValue.java:11:1: compiler.err.invalid.repeatable.annotation.value.return: FooContainer, Foo, Foo[]\n3 errors\n");
        fixture("WrongReturnTypeForValue.java",
                "\n\n\n\n\n\n\n\nimport java.lang.annotation.Repeatable;\n\n@Repeatable(FooContainer.class)\n@interface Foo {\n    int getNumbers();\n}\n\n@interface FooContainer{\n    Foo value();     // wrong return type\n}\n\n@Foo @Foo\npublic class WrongReturnTypeForValue {}\n");
        checkCompile(true, "WrongReturnTypeForValue.out", "-XDrawDiagnostics", "WrongReturnTypeForValue.java");
    }
}
