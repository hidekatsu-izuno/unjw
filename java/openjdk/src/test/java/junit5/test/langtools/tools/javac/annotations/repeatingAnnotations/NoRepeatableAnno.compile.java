// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/repeatingAnnotations/NoRepeatableAnno.java
class Compilec71f60b0ea15Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/repeatingAnnotations");
        fixture("NoRepeatableAnno.out",
                "NoRepeatableAnno.java:11:6: compiler.err.duplicate.annotation.missing.container: Foo\n1 error\n");
        fixture("NoRepeatableAnno.java",
                "\n\n\n\n\n\n\n\n@interface Foo {}\n\n@Foo @Foo\npublic class NoRepeatableAnno {}\n");
        checkCompile(true, "NoRepeatableAnno.out", "-XDrawDiagnostics", "NoRepeatableAnno.java");
    }
}
