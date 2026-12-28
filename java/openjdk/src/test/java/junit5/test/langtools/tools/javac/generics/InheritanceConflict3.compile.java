// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/InheritanceConflict3.java
class Compilee4eb27c38191Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("InheritanceConflict3.out",
                "InheritanceConflict3.java:14:10: compiler.err.name.clash.same.erasure: f(java.lang.Object), f(T)\nInheritanceConflict3.java:17:1: compiler.err.concrete.inheritance.conflict: f(java.lang.Object), inheritance.conflict3.X1, f(T), inheritance.conflict3.X1, inheritance.conflict3.X1\n2 errors\n");
        fixture("InheritanceConflict3.java",
                "\n\n\n\n\n\n\n\n\npackage inheritance.conflict3;\n\nclass X1<T> {\n    int f(T t) { throw null; }\n    void f(Object o) {}\n}\n\nclass X2 extends X1 {\n}\n");
        checkCompile(true, "InheritanceConflict3.out", "-XDrawDiagnostics", "InheritanceConflict3.java");
    }
}
