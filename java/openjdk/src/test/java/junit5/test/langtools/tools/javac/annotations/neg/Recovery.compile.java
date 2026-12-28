// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Recovery.java
class Compile38319bdfd4e1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Recovery.out",
                "Recovery.java:12:2: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.annotation.RetentionPolicy, java.lang.annotation.Annotation)\n1 error\n");
        fixture("Recovery.java",
                "\n\n\n\n\n\n\n\n\nimport java.lang.annotation.*;\n\n@RetentionPolicy(RetentionPolicy.RUNTIME)\npublic @interface Recovery {}\n");
        checkCompile(true, "Recovery.out", "-XDrawDiagnostics", "Recovery.java");
    }
}
