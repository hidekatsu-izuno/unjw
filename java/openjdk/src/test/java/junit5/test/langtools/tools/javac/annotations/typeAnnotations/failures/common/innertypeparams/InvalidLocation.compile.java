// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/innertypeparams/InvalidLocation.java
class Compile6cb93af21f8dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/innertypeparams");
        fixture("InvalidLocation.out",
                "InvalidLocation.java:10:17: compiler.err.annotation.type.not.applicable.to.type: A\n1 error\n");
        fixture("InvalidLocation.java",
                "\n\n\n\n\n\n\nclass InvalidLocation {\n  void innermethod() {\n    class Inner<@A K> {}\n  }\n}\n\n@java.lang.annotation.Target(java.lang.annotation.ElementType.TYPE)\n@interface A { }\n");
        checkCompile(true, "InvalidLocation.out", "-XDrawDiagnostics", "InvalidLocation.java");
    }
}
