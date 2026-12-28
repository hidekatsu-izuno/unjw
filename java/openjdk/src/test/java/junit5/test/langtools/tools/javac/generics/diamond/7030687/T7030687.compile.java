// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/7030687/T7030687.java
class Compile39b11537e149Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/7030687");
        fixture("T7030687.out",
                "T7030687.java:15:30: compiler.err.cant.apply.diamond.1: T7030687<X>.Member, (compiler.misc.diamond.non.generic: T7030687<X>.Member)\nT7030687.java:16:30: compiler.err.cant.apply.diamond.1: T7030687.Nested, (compiler.misc.diamond.non.generic: T7030687.Nested)\nT7030687.java:17:28: compiler.err.cant.apply.diamond.1: Local, (compiler.misc.diamond.non.generic: Local)\n3 errors\n");
        fixture("T7030687.java",
                "\n\n\n\n\n\n\nclass T7030687<X> {\n    class Member { }\n    static class Nested {}\n\n    void test() {\n        class Local {}\n\n        Member m = new Member<>();\n        Nested n = new Nested<>();\n        Local l = new Local<>();\n    }\n}\n");
        checkCompile(true, "T7030687.out", "-XDrawDiagnostics", "T7030687.java");
    }
}
