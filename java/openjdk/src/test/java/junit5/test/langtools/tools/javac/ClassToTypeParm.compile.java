// OpenJDK 25 compiler fixture: test/langtools/tools/javac/ClassToTypeParm.java
class Compilebed3acd4ba47Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("ClassToTypeParm.out",
                "ClassToTypeParm.java:12:15: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.Class, T)\n1 error\n");
        fixture("ClassToTypeParm.java",
                "\n\n\n\n\n\n\n\n\nclass ClassToTypeParm<T> {\n    void f(Class c) {\n        T t = c;\n    }\n}\n");
        checkCompile(true, "ClassToTypeParm.out", "-XDrawDiagnostics", "ClassToTypeParm.java");
    }
}
