// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/InheritanceConflict.java
class Compile35a8c76bfb90Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("InheritanceConflict.out",
                "InheritanceConflict.java:20:1: compiler.err.concrete.inheritance.conflict: f(T), inheritance.conflict.B<java.lang.String>, f(java.lang.String), inheritance.conflict.A<java.lang.String>, inheritance.conflict.B<java.lang.String>\n1 error\n");
        fixture("InheritanceConflict.java",
                "\n\n\n\n\n\n\n\n\npackage inheritance.conflict;\n\nclass A<T> {\n    void f(String s) {}\n}\n\nclass B<T> extends A<T> {\n    void f(T t) {}\n}\n\nclass C extends B<String> {\n}\n");
        checkCompile(true, "InheritanceConflict.out", "-XDrawDiagnostics", "InheritanceConflict.java");
    }
}
