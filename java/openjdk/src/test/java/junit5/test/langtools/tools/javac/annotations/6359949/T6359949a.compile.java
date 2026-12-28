// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/6359949/T6359949a.java
class Compile149b90832e98Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/6359949");
        fixture("T6359949a.out",
                "T6359949a.java:15:5: compiler.err.static.methods.cannot.be.annotated.with.override\n1 error\n");
        fixture("T6359949a.java",
                "\n\n\n\n\n\n\nclass Example {\n    public static void example() {\n\n    }\n}\n\nclass Test extends Example {\n    @Override\n    public static void example() {\n\n    }\n}\n");
        checkCompile(true, "T6359949a.out", "-XDrawDiagnostics", "T6359949a.java");
    }
}
