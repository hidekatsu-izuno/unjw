// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Z13.java
class Compile6e4a824a96c5Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Z13.out",
                "Z13.java:11:20: compiler.err.throws.not.allowed.in.intf.annotation\n1 error\n");
        fixture("Z13.java",
                "\n\n\n\n\n\n\n\n\n@interface An {\n    int a() throws NullPointerException;\n}\n");
        checkCompile(true, "Z13.out", "-XDrawDiagnostics", "Z13.java");
    }
}
