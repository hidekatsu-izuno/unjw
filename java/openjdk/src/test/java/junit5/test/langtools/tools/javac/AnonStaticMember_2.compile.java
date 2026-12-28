// OpenJDK 25 compiler fixture: test/langtools/tools/javac/AnonStaticMember_2.java
class Compilee5b98ffbd671Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("AnonStaticMember_2.out",
                "AnonStaticMember_2.java:13:21: compiler.err.icls.cant.have.static.decl: compiler.misc.anonymous.class: AnonStaticMember_2$1\n1 error\n");
        fixture("AnonStaticMember_2.java",
                "\n\n\n\n\n\n\n\n\n\nclass AnonStaticMember_2 {\n    Object x = new Object() {\n        static void test() {}\n    };\n}\n");
        checkCompile(true, "AnonStaticMember_2.out", "--release", "15", "-XDrawDiagnostics", "AnonStaticMember_2.java");
        checkCompile(false, null, "AnonStaticMember_2.java");
    }
}
