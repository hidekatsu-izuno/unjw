// OpenJDK 25 compiler fixture: test/langtools/tools/javac/AnonStaticMember_1.java
class Compile61327e7d423dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("AnonStaticMember_1.out",
                "AnonStaticMember_1.java:13:20: compiler.err.icls.cant.have.static.decl: compiler.misc.anonymous.class: AnonStaticMember_1$1\n1 error\n");
        fixture("AnonStaticMember_1.java",
                "\n\n\n\n\n\n\n\n\n\nclass AnonStaticMember_1 {\n    Object x = new Object() {\n        static int y;\n    };\n}\n");
        checkCompile(true, "AnonStaticMember_1.out", "--release", "15", "-XDrawDiagnostics", "AnonStaticMember_1.java");
        checkCompile(false, null, "AnonStaticMember_1.java");
    }
}
