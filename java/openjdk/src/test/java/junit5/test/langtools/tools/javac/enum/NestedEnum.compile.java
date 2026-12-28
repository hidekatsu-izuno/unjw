// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/NestedEnum.java
class Compile623ee64bb15aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("NestedEnum.out",
                "NestedEnum.java:13:9: compiler.err.static.declaration.not.allowed.in.inner.classes\n1 error\n");
        fixture("NestedEnum.java",
                "\n\n\n\n\n\n\n\n\n\nclass NestedEnum {\n    class Inner {\n        enum NotAllowedInNonStaticInner {}\n    }\n}\n");
        checkCompile(true, "NestedEnum.out", "-XDrawDiagnostics", "--release", "15", "NestedEnum.java");
        checkCompile(false, null, "NestedEnum.java");
    }
}
