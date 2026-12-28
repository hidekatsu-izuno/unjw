// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/UncheckedArray.java
class Compile353f70d6614dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("UncheckedArray.out",
                "UncheckedArray.java:14:20: compiler.err.generic.array.creation\n1 error\n");
        fixture("UncheckedArray.java",
                "\n\n\n\n\n\n\n\n\npackage unchecked.array;\n\nclass J<T> {\n    {\n        Object o = new T[3][];\n    }\n}\n");
        checkCompile(true, "UncheckedArray.out", "-XDrawDiagnostics", "UncheckedArray.java");
    }
}
