// OpenJDK 25 compiler fixture: test/langtools/tools/doclint/multipackage/MultiPackage.java
class Compile2b9c3efefac2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/doclint/multipackage");
        fixture("MultiPackage.out",
                "Test1.java:4:4: compiler.err.proc.messager: element not allowed in documentation comments: <html>\nTest1.java:4:4: compiler.err.proc.messager: element not closed: html\nTest2.java:4:4: compiler.err.proc.messager: element not allowed in documentation comments: <html>\nTest2.java:4:4: compiler.err.proc.messager: element not closed: html\n4 errors\n");
        fixture("p1/Test1.java",
                "/*/nodynamiccopyright/*/\npackage p1;\n\n/**<html>*/\npublic class Test1 {}\n");
        fixture("p2/Test2.java",
                "/*/nodynamiccopyright/*/\npackage p2;\n\n/**<html>*/\npublic class Test2 {}\n");
        checkCompile(true, "MultiPackage.out", "-Xdoclint:html", "-Xdoclint/package:p1", "-Xdoclint/package:p2", "-XDrawDiagnostics", "p1/Test1.java", "p2/Test2.java");
    }
}
