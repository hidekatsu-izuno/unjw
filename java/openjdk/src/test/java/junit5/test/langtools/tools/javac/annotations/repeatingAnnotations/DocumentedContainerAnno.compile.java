// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/repeatingAnnotations/DocumentedContainerAnno.java
class Compile4af0ed195bddTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/repeatingAnnotations");
        fixture("DocumentedContainerAnno.out",
                "DocumentedContainerAnno.java:13:1: compiler.err.invalid.repeatable.annotation.not.documented: FooContainer, Foo\n1 error\n");
        fixture("DocumentedContainerAnno.java",
                "\n\n\n\n\n\n\n\nimport java.lang.annotation.Repeatable;\nimport java.lang.annotation.Documented;\n\n@Documented\n@Repeatable(FooContainer.class)\n@interface Foo {}\n\n@interface FooContainer{\n    Foo[] value();\n}\n\n@Foo @Foo\npublic class DocumentedContainerAnno {}\n");
        checkCompile(true, "DocumentedContainerAnno.out", "-XDrawDiagnostics", "DocumentedContainerAnno.java");
    }
}
