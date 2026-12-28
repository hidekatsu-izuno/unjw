// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/repeatingAnnotations/InheritedContainerAnno.java
class Compilea9f2be7eb49cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/repeatingAnnotations");
        fixture("InheritedContainerAnno.out",
                "InheritedContainerAnno.java:13:1: compiler.err.invalid.repeatable.annotation.not.inherited: FooContainer, Foo\n1 error\n");
        fixture("InheritedContainerAnno.java",
                "\n\n\n\n\n\n\n\nimport java.lang.annotation.Repeatable;\nimport java.lang.annotation.Inherited;\n\n@Inherited\n@Repeatable(FooContainer.class)\n@interface Foo {}\n\n@interface FooContainer{\n    Foo[] value();\n}\n\n@Foo @Foo\npublic class InheritedContainerAnno {}\n\n");
        checkCompile(true, "InheritedContainerAnno.out", "-XDrawDiagnostics", "InheritedContainerAnno.java");
    }
}
