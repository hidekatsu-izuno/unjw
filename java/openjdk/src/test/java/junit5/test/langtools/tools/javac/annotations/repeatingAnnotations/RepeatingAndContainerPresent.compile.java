// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/repeatingAnnotations/RepeatingAndContainerPresent.java
class Compile974fc2d41a5dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/repeatingAnnotations");
        fixture("RepeatingAndContainerPresent.out",
                "RepeatingAndContainerPresent.java:20:1: compiler.err.invalid.repeatable.annotation.repeated.and.container.present: Foos\n1 error\n");
        fixture("RepeatingAndContainerPresent.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\n\n@Repeatable(Foos.class)\n@interface Foo {}\n\n@interface Foos {\n    Foo[] value();\n}\n\n\n@Foo\n@Foo\n@Foos({})\npublic class RepeatingAndContainerPresent {}\n");
        checkCompile(true, "RepeatingAndContainerPresent.out", "-XDrawDiagnostics", "RepeatingAndContainerPresent.java");
    }
}
