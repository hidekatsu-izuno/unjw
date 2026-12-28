// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/rest/InvalidLocation.java
class Compilee3536a11129cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/rest");
        fixture("InvalidLocation.out",
                "InvalidLocation.java:11:9: compiler.err.annotation.type.not.applicable.to.type: A\n1 error\n");
        fixture("InvalidLocation.java",
                "\n\n\n\n\n\n\n\nclass InvalidLocation {\n  void test() {\n    new @A String();\n  }\n}\n\n@java.lang.annotation.Target(java.lang.annotation.ElementType.TYPE)\n@interface A { }\n");
        checkCompile(true, "InvalidLocation.out", "-XDrawDiagnostics", "InvalidLocation.java");
    }
}
