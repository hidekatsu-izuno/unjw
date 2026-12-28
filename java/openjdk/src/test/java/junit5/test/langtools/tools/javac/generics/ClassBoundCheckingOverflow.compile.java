// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/ClassBoundCheckingOverflow.java
class Compile6262259e92f5Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("ClassBoundCheckingOverflow.out",
                "ClassBoundCheckingOverflow.java:10:70: compiler.err.type.found.req: (compiler.misc.type.parameter: E), (compiler.misc.type.req.class)\nClassBoundCheckingOverflow.java:11:73: compiler.err.type.found.req: (compiler.misc.type.parameter: E), (compiler.misc.type.req.class)\n2 errors\n");
        fixture("ClassBoundCheckingOverflow.java",
                "\n\n\n\n\n\n\n\npublic class ClassBoundCheckingOverflow {\n    abstract class InfiniteLoop1<E extends InfiniteLoop1<E>> extends E {}\n    abstract class InfiniteLoop2<E extends InfiniteLoop2<E>> implements E {}\n}\n");
        checkCompile(true, "ClassBoundCheckingOverflow.out", "-XDrawDiagnostics", "ClassBoundCheckingOverflow.java");
    }
}
