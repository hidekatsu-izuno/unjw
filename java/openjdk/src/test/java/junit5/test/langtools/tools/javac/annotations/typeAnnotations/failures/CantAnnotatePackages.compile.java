// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/CantAnnotatePackages.java
class Compile8f89e725d49cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures");
        fixture("CantAnnotatePackages.out",
                "CantAnnotatePackages.java:16:14: compiler.err.cant.resolve.location: kindname.class, java, , , (compiler.misc.location: kindname.class, CantAnnotatePackages, null)\nCantAnnotatePackages.java:17:9: compiler.err.cant.resolve.location: kindname.class, lang, , , (compiler.misc.location: kindname.package, java, null)\nCantAnnotatePackages.java:18:14: compiler.err.cant.resolve.location: kindname.class, lang, , , (compiler.misc.location: kindname.package, java, null)\nCantAnnotatePackages.java:14:18: compiler.err.type.annotation.inadmissible: (compiler.misc.type.annotation.1: @TA), java.lang, @TA java.lang.Object\n4 errors\n");
        fixture("CantAnnotatePackages.java",
                "\n\n\n\n\n\n\n\nimport java.lang.annotation.*;\nimport java.util.List;\n\nclass CantAnnotatePackages {\n    // Before a package component:\n    @TA java.lang.Object of1;\n\n    List<@TA java.lang.Object> of2;\n    java. @TA lang.Object of3;\n    List<java. @TA lang.Object> of4;\n}\n\n@Target(ElementType.TYPE_USE)\n@interface TA { }\n");
        checkCompile(true, "CantAnnotatePackages.out", "-XDrawDiagnostics", "CantAnnotatePackages.java");
    }
}
