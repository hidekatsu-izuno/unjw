// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/typeparams/InvalidLocation.java
class Compile115c8a1552ccTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/typeparams");
        fixture("InvalidLocation.out",
                "InvalidLocation.java:9:23: compiler.err.annotation.type.not.applicable.to.type: A\n1 error\n");
        fixture("InvalidLocation.java",
                "\n\n\n\n\n\n\n\nclass InvalidLocation<@A K> {\n}\n\n@java.lang.annotation.Target(java.lang.annotation.ElementType.TYPE)\n@interface A { }\n");
        checkCompile(true, "InvalidLocation.out", "-XDrawDiagnostics", "InvalidLocation.java");
    }
}
