// OpenJDK 25 compiler fixture: test/langtools/tools/javac/ImplicitClass/SourceLevelErrorPosition.java
class Compile8aa764504bf2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/ImplicitClass");
        fixture("SourceLevelErrorPosition.out",
                "SourceLevelErrorPosition.java:8:1: compiler.err.feature.not.supported.in.source.plural: (compiler.misc.feature.implicit.classes), 24, 25\n1 error\n");
        fixture("SourceLevelErrorPosition.java",
                "\n\n\n\n\n\nclass Nested {}\nvoid main() {\n    System.err.println(\"\");\n}\nvoid test() {\n    System.err.println(\"\");\n}\n");
        checkCompile(true, "SourceLevelErrorPosition.out", "--release", "24", "-XDrawDiagnostics", "SourceLevelErrorPosition.java");
    }
}
