// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/Scopes.java
class Compileadea50411de8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures");
        fixture("Scopes.out",
                "Scopes.java:10:2: compiler.err.cant.resolve: kindname.class, InnerTA, , \nScopes.java:11:34: compiler.err.cant.resolve: kindname.class, InnerTA, , \nScopes.java:11:15: compiler.err.cant.resolve: kindname.class, InnerTA, , \n3 errors\n");
        fixture("Scopes.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\n\n@InnerTA\nclass Scopes<@InnerTA T extends @InnerTA Object> {\n    // The simple name TA is not in scope on header of class.\n    // One has to use @Scopes.TA.\n    @Target(ElementType.TYPE_USE)\n    @interface InnerTA { };\n}\n");
        checkCompile(true, "Scopes.out", "-XDrawDiagnostics", "Scopes.java");
    }
}
