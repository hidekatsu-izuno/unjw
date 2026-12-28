// OpenJDK 25 compiler fixture: test/langtools/tools/javac/7085024/T7085024.java
class Compile01dcb0fc0a02Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/7085024");
        fixture("T7085024.out",
                "T7085024.java:11:32: compiler.err.cant.resolve.location: kindname.class, NonExistentClass, , , (compiler.misc.location: kindname.class, T7085024, null)\n1 error\n");
        fixture("T7085024.java",
                "\n\n\n\n\n\n\nclass T7085024 {\n    T7085024 (boolean ret) { } //internal error goes away if constructor accepts a reference type\n\n    T7085024 f = new T7085024((NonExistentClass) null );\n}\n");
        checkCompile(true, "T7085024.out", "-XDrawDiagnostics", "T7085024.java");
    }
}
