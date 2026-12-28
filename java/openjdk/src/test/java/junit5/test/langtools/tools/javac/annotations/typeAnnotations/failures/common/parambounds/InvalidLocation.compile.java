// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/parambounds/InvalidLocation.java
class Compileb03494d2e97eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/parambounds");
        fixture("InvalidLocation.out",
                "InvalidLocation.java:9:33: compiler.err.annotation.type.not.applicable.to.type: A\n1 error\n");
        fixture("InvalidLocation.java",
                "\n\n\n\n\n\n\n\nclass InvalidLocation<K extends @A Object> {\n}\n\n@java.lang.annotation.Target(java.lang.annotation.ElementType.TYPE)\n@interface A { }\n");
        checkCompile(true, "InvalidLocation.out", "-XDrawDiagnostics", "InvalidLocation.java");
    }
}
