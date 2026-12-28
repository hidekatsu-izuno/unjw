// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/repeatingAnnotations/BaseAnnoAsContainerAnno.java
class Compilee31aa74e3a11Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/repeatingAnnotations");
        fixture("BaseAnnoAsContainerAnno.out",
                "BaseAnnoAsContainerAnno.java:13:11: compiler.err.cyclic.annotation.element: Foo\n1 error\n");
        fixture("BaseAnnoAsContainerAnno.java",
                "\n\n\n\n\n\n\n\nimport java.lang.annotation.Repeatable;\n\n@Repeatable(Foo.class)\n@interface Foo {\n    Foo[] value() default {};\n}\n\n@Foo @Foo\npublic class BaseAnnoAsContainerAnno {}\n\n");
        checkCompile(true, "BaseAnnoAsContainerAnno.out", "-XDrawDiagnostics", "BaseAnnoAsContainerAnno.java");
    }
}
