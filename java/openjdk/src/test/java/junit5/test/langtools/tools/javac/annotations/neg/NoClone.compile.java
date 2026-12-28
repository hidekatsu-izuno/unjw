// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/NoClone.java
class Compile8f2b6c4967c0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("NoClone.out",
                "NoClone.java:10:5: compiler.err.invalid.annotation.member.type\nNoClone.java:10:12: compiler.err.intf.annotation.member.clash: clone(), java.lang.Object\n2 errors\n");
        fixture("NoClone.java",
                "\n\n\n\n\n\n\n\npublic @interface NoClone {\n    Object clone();\n}\n");
        checkCompile(true, "NoClone.out", "-XDrawDiagnostics", "NoClone.java");
    }
}
