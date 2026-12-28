// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/NoObjectMethods.java
class Compileed8b56e03a68Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("NoObjectMethods.out",
                "NoObjectMethods.java:10:9: compiler.err.intf.annotation.member.clash: clone(), java.lang.Object\n1 error\n");
        fixture("NoObjectMethods.java",
                "\n\n\n\n\n\n\n\npublic @interface NoObjectMethods {\n    int clone();\n}\n");
        checkCompile(true, "NoObjectMethods.out", "-XDrawDiagnostics", "NoObjectMethods.java");
    }
}
