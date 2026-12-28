// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/IncompatibleTypes.java
class Compilea5fbd8119709Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures");
        fixture("IncompatibleTypes.out",
                "IncompatibleTypes.java:12:12: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.util.List<java.lang.String>, java.util.List<java.lang.Number>)\n1 error\n");
        fixture("IncompatibleTypes.java",
                "\n\n\n\n\n\nimport java.lang.annotation.*;\nimport java.util.List;\n\nclass IncompatibleTypes {\n  List<@A Number> f(List<String> xs) {\n    return xs;\n  }\n}\n\n@Target(ElementType.TYPE_USE)\n@interface A { }\n");
        checkCompile(true, "IncompatibleTypes.out", "-XDrawDiagnostics", "IncompatibleTypes.java");
    }
}
