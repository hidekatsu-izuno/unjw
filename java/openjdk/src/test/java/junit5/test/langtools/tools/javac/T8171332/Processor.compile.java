// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8171332/Processor.java
class Compile159a7b1f5f99Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8171332");
        fixture("Processor.out",
                "Buggy.java:3:35: compiler.err.intf.expected.here\nBuggy.java:3:13: compiler.err.cyclic.inheritance: Buggy\nBuggy.java:3:1: compiler.err.annotation.type.not.applicable\n3 errors\n");
        fixture("Buggy.java",
                "/* /nodynamiccopyright/ */\n\n@Deprecated enum Buggy implements Buggy {}\n");
        fixture("Processor.java", "\n\n\n\n\n\n\n\n\n\nimport java.util.Set;\nimport javax.annotation.processing.*;\nimport javax.lang.model.element.TypeElement;\n\n@SupportedAnnotationTypes(\"*\")\npublic class Processor extends AbstractProcessor {\n    @Override\n    public boolean process(Set<? extends TypeElement> set, RoundEnvironment roundEnvironment) {\n        return false;\n    }\n}\n");
        checkCompile(false, null, "-proc:none", "Processor.java");
        checkCompile(true, "Processor.out", "-XDrawDiagnostics", "-processor", "Processor", "Buggy.java");
    }
}
