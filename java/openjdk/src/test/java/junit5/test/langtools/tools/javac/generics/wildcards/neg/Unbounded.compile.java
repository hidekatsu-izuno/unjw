// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/wildcards/neg/Unbounded.java
class Compilefcc549ababa9Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/wildcards/neg");
        fixture("Unbounded.out",
                "Unbounded.java:14:29: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: compiler.misc.type.captureof: 1, ?, java.lang.String)\n1 error\n");
        fixture("Unbounded.java",
                "\n\n\n\n\n\n\n\n\nimport java.util.Stack;\nclass Bug {\n    void f() {\n        Stack<?> stack = null;\n        String o = stack.pop();\n    }\n}\n");
        checkCompile(true, "Unbounded.out", "-XDrawDiagnostics", "Unbounded.java");
    }
}
