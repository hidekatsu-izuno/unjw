// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/repeatingAnnotations/RepeatingTargetNotAllowed.java
class Compile99e012dc7a11Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/repeatingAnnotations");
        fixture("RepeatingTargetNotAllowed.out",
                "RepeatingTargetNotAllowed.java:20:5: compiler.err.invalid.repeatable.annotation.not.applicable: Foos, f\n1 error\n");
        fixture("RepeatingTargetNotAllowed.java",
                "\n\n\n\n\n\n\n\nimport java.lang.annotation.*;\n\n@Repeatable(Foos.class)\n@interface Foo {}\n\n@Target(ElementType.ANNOTATION_TYPE)\n@interface Foos {\n    Foo[] value();\n}\n\npublic class RepeatingTargetNotAllowed {\n    @Foo @Foo int f = 0;\n}\n");
        checkCompile(true, "RepeatingTargetNotAllowed.out", "-XDrawDiagnostics", "RepeatingTargetNotAllowed.java");
    }
}
