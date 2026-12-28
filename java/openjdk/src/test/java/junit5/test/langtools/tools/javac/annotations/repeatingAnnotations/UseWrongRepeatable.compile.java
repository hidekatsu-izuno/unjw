// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/repeatingAnnotations/UseWrongRepeatable.java
class Compiled78af15c0b97Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/repeatingAnnotations");
        fixture("UseWrongRepeatable.out",
                "UseWrongRepeatable.java:17:1: compiler.err.invalid.repeatable.annotation.value.return: java.lang.annotation.Target, java.lang.annotation.ElementType[], UseWrongRepeatable[]\nUseWrongRepeatable.java:17:21: compiler.err.invalid.repeatable.annotation.value.return: java.lang.annotation.Target, java.lang.annotation.ElementType[], UseWrongRepeatable[]\nUseWrongRepeatable.java:14:1: compiler.err.invalid.repeatable.annotation.value.return: java.lang.annotation.Target, java.lang.annotation.ElementType[], UseWrongRepeatable[]\n3 errors\n");
        fixture("UseWrongRepeatable.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\n\n@interface Foos {\n    UseWrongRepeatable[] value();\n}\n\n@Repeatable(Target.class)\npublic @interface UseWrongRepeatable {}\n\n@UseWrongRepeatable @UseWrongRepeatable\n@interface Foo {}\n");
        checkCompile(true, "UseWrongRepeatable.out", "-XDrawDiagnostics", "UseWrongRepeatable.java");
    }
}
