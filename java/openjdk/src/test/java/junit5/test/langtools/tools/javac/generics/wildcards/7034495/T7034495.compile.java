// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/wildcards/7034495/T7034495.java
class Compile40839f5b56b0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/wildcards/7034495");
        fixture("T7034495.out",
                "T7034495.java:17:17: compiler.err.types.incompatible: T7034495.B<compiler.misc.type.captureof: 1, ?>, T7034495.A<compiler.misc.type.captureof: 2, ?>, (compiler.misc.incompatible.diff.ret: foo, )\n1 error\n");
        fixture("T7034495.java",
                "\n\n\n\n\n\nclass T7034495 {\n\n    interface A<T> {\n        T foo();\n    }\n\n    interface B<T> {\n        T foo();\n    }\n\n    interface C<T extends A<?> & B<?>> { }\n\n}\n");
        checkCompile(true, "T7034495.out", "-XDrawDiagnostics", "T7034495.java");
    }
}
