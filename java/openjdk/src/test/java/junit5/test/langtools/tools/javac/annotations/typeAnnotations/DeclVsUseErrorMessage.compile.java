// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/DeclVsUseErrorMessage.java
class Compilea9310dbbca66Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations");
        fixture("DeclVsUseErrorMessage.out",
                "DeclVsUseErrorMessage.java:17:5: compiler.err.annotation.type.not.applicable\nDeclVsUseErrorMessage.java:21:23: compiler.err.annotation.type.not.applicable.to.type: DeclVsUseErrorMessage.A\n2 errors\n");
        fixture("DeclVsUseErrorMessage.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\nimport java.util.ArrayList;\n\nclass DeclVsUseErrorMessage {\n\n    @Target(ElementType.METHOD)\n    @interface A {}\n\n    // Should trigger a \"decl\" warning\n    @A int i;\n\n    // Should trigger a \"use\" warning\n    {\n        new ArrayList<@A String>();\n    }\n}\n");
        checkCompile(true, "DeclVsUseErrorMessage.out", "-XDrawDiagnostics", "DeclVsUseErrorMessage.java");
    }
}
