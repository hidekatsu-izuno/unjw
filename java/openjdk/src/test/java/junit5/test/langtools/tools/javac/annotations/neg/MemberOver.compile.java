// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/MemberOver.java
class Compilefad6ae7db65eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("MemberOver.out",
                "MemberOver.java:13:9: compiler.err.intf.annotation.member.clash: hashCode(), java.lang.annotation.Annotation\n1 error\n");
        fixture("MemberOver.java",
                "\n\n\n\n\n\n\n\n\npackage memberOver;\n\n@interface T {\n    int hashCode();\n}\n");
        checkCompile(true, "MemberOver.out", "-XDrawDiagnostics", "MemberOver.java");
    }
}
