// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8175198/AnnotationsAndFormalParamsTest.java
class Compile700559c14091Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8175198");
        fixture("AnnotationsAndFormalParamsTest.out",
                "AnnotationsAndFormalParamsTest.java:9:19: compiler.err.intf.annotation.members.cant.have.params\nAnnotationsAndFormalParamsTest.java:10:44: compiler.err.intf.annotation.members.cant.have.params\n2 errors\n");
        fixture("AnnotationsAndFormalParamsTest.java",
                "\n\n\n\n\n\n\n@interface AnnotationsAndFormalParamsTest {\n    int value(int i);\n    int foo(AnnotationsAndFormalParamsTest this);\n}\n");
        checkCompile(true, "AnnotationsAndFormalParamsTest.out", "-XDrawDiagnostics", "-Werror", "-Xlint:unchecked", "AnnotationsAndFormalParamsTest.java");
    }
}
