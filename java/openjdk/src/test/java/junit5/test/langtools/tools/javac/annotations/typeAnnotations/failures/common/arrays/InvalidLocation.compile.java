// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/arrays/InvalidLocation.java
class Compile69d9cdc77bf4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/arrays");
        fixture("InvalidLocation.out",
                "InvalidLocation.java:11:12: compiler.err.annotation.type.not.applicable.to.type: A\n1 error\n");
        fixture("InvalidLocation.java",
                "\n\n\n\n\n\n\n\nclass InvalidLocation {\n  void test() {\n    String @A [] s;\n  }\n}\n\n@java.lang.annotation.Target(java.lang.annotation.ElementType.TYPE)\n@interface A { }\n");
        checkCompile(true, "InvalidLocation.out", "-XDrawDiagnostics", "InvalidLocation.java");
    }
}
