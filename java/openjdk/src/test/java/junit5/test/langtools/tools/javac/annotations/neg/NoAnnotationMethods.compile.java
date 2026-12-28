// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/NoAnnotationMethods.java
class Compile9a1a53d7ead9Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("NoAnnotationMethods.out",
                "NoAnnotationMethods.java:10:9: compiler.err.intf.annotation.member.clash: annotationType(), java.lang.annotation.Annotation\n1 error\n");
        fixture("NoAnnotationMethods.java",
                "\n\n\n\n\n\n\n\npublic @interface NoAnnotationMethods {\n    int annotationType();\n}\n");
        checkCompile(true, "NoAnnotationMethods.out", "-XDrawDiagnostics", "NoAnnotationMethods.java");
    }
}
