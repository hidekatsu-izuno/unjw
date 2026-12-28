// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/CantAnnotateMissingSymbol.java
class Compile64940dba6146Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures");
        fixture("CantAnnotateMissingSymbol.out",
                "CantAnnotateMissingSymbol.java:12:14: compiler.err.cant.resolve.location: kindname.class, NoSuch, , , (compiler.misc.location: kindname.class, CantAnnotateMissingSymbol, null)\n1 error\n");
        fixture("CantAnnotateMissingSymbol.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\nimport java.util.List;\n\nclass CantAnnotateMissingSymbol {\n    List<@TA NoSuch> x;\n}\n\n@Target(ElementType.TYPE_USE)\n@interface TA { }\n");
        checkCompile(true, "CantAnnotateMissingSymbol.out", "-XDrawDiagnostics", "CantAnnotateMissingSymbol.java");
    }
}
