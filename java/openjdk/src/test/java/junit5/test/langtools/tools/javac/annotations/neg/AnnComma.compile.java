// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/AnnComma.java
class Compile9fb1e9bdb762Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("AnnComma.out",
                "AnnComma.java:12:36: compiler.err.illegal.start.of.expr\nAnnComma.java:14:39: compiler.err.illegal.start.of.expr\n2 errors\n");
        fixture("AnnComma.java",
                "\n\n\n\n\n\n\n\n\npackage annComma;\n\n@ann1(isStatic=false,type=\"class\" ,)\nclass TestM4 {\n    @ann1(type=\"class\",isStatic=false,) public void myMethod() {\n        System.out.println(\" In side the myMethod\");\n    }\n}\n\n@interface ann1 {\n    String type();\n    boolean isStatic();\n}\n");
        checkCompile(true, "AnnComma.out", "-XDrawDiagnostics", "AnnComma.java");
    }
}
