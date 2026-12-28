// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T6663588.java
class Compilebf06147b8c40Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T6663588.out",
                "T6663588.java:9:8: compiler.err.cyclic.inheritance: T6663588\n1 error\n");
        fixture("T6663588.java",
                "\n\n\n\n\n\n\n\npublic class T6663588<T extends T6663588.Inner> extends T6663588 {\n     class Inner extends T6663588.Inner {}\n}\n");
        checkCompile(true, "T6663588.out", "-XDrawDiagnostics", "T6663588.java");
    }
}
