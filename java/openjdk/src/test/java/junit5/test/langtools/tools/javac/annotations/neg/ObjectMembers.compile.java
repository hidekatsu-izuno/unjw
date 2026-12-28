// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/ObjectMembers.java
class Compiled94a01c795abTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("ObjectMembers.out",
                "ObjectMembers.java:10:16: compiler.err.no.annotation.member: hashCode, ObjectMembers\n1 error\n");
        fixture("ObjectMembers.java",
                "\n\n\n\n\n\n\n\n\n@ObjectMembers(hashCode = 23)\n@interface ObjectMembers {}\n");
        checkCompile(true, "ObjectMembers.out", "-XDrawDiagnostics", "ObjectMembers.java");
    }
}
