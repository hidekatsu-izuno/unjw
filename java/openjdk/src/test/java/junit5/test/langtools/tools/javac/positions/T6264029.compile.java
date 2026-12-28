// OpenJDK 25 compiler fixture: test/langtools/tools/javac/positions/T6264029.java
class Compile95d8659efe5aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/positions");
        fixture("T6264029.java",
                "\n\n\n\n\n\n\n\n\nclass T6264029A<T,K> {\n    public T6264029A(K k) {}\n}\n\npublic class T6264029 {\n    T6264029A a = new T6264029A(\"saaa\") {\n            public void getNoneTest() {}\n        };\n}\n");
        fixture("T6264029.out",
                "T6264029.java:15:41: compiler.warn.unchecked.call.mbr.of.raw.type: T6264029A(K), T6264029A\n1 warning\n");
        checkCompile(false, null, "-Xlint:unchecked", "-XDdev", "T6264029.java");
        checkCompile(false, "T6264029.out", "-Xlint:unchecked", "-XDdev", "-XDrawDiagnostics", "T6264029.java");
    }
}
