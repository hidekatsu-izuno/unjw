// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typevars/6804733/T6804733.java
class Compile0c629366dc5aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typevars/6804733");
        fixture("T6804733.out",
                "T6804733.java:11:20: compiler.err.type.var.may.not.be.followed.by.other.bounds\n1 error\n");
        fixture("T6804733.java",
                "\n\n\n\n\n\n\n\nimport java.util.ArrayList;\nclass T6804733<S> extends ArrayList<S> {\n    <T extends S & S> void m() {}\n}\n");
        checkCompile(true, "T6804733.out", "-XDrawDiagnostics", "T6804733.java");
    }
}
