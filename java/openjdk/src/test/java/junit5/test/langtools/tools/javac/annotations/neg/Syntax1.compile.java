// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Syntax1.java
class Compile916c6956ceb8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Syntax1.out",
                "Syntax1.java:17:20: compiler.err.annotation.value.must.be.name.value\nSyntax1.java:17:40: compiler.err.annotation.value.must.be.name.value\nSyntax1.java:17:1: compiler.err.annotation.missing.default.value: java.lang.annotation.Target, value\n3 errors\n");
        fixture("Syntax1.java",
                "\n\n\n\n\n\n\n\n\npackage syntax1;\n\nimport java.lang.annotation.*;\nimport java.util.*;\n\n@Documented\n@Retention(RetentionPolicy.RUNTIME)\n@Target(ElementType.METHOD, ElementType.TYPE)\npublic @interface Syntax1\n{\n    String elementName();\n}\n");
        checkCompile(true, "Syntax1.out", "-XDrawDiagnostics", "Syntax1.java");
    }
}
