// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/AbstractEmptyEnum.java
class Compile36e63146dbf4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("AbstractEmptyEnum.out",
                "AbstractEmptyEnum.java:10:8: compiler.err.does.not.override.abstract: AbstractEmptyEnum, m(), AbstractEmptyEnum\n1 error\n");
        fixture("AbstractEmptyEnum.java",
                "\n\n\n\n\n\n\n\n\npublic enum AbstractEmptyEnum {\n    ;\n    abstract void m();\n}\n");
        checkCompile(true, "AbstractEmptyEnum.out", "-XDrawDiagnostics", "AbstractEmptyEnum.java");
    }
}
