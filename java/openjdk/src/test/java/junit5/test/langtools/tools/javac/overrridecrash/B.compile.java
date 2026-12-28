// OpenJDK 25 compiler fixture: test/langtools/tools/javac/overrridecrash/B.java
class Compile84de501a4a16Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/overrridecrash");
        fixture("B.out",
                "B.java:12:27: compiler.err.illegal.combination.of.modifiers: private, protected\nA.java:4:27: compiler.err.illegal.combination.of.modifiers: private, protected\n2 errors\n");
        fixture("B.java",
                "\n\n\n\n\n\n\n\n\npublic class B extends A\n{\n    private protected int m() { return 0; }\n}\n");
        fixture("A.java", "/* /nodynamiccopyright/ */\n\npublic class A {\n    private protected int m() { return -1; }\n}\n");
        checkCompile(true, "B.out", "-XDrawDiagnostics", "B.java");
    }
}
