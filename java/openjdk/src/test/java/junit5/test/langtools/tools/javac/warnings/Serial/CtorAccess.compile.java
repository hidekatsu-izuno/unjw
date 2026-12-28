// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/Serial/CtorAccess.java
class Compilebb0a20cae6efTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings/Serial");
        fixture("CtorAccess.out",
                "CtorAccess.java:16:12: compiler.warn.serializable.missing.access.no.arg.ctor: CtorAccess\nCtorAccess.java:31:5: compiler.warn.serializable.missing.access.no.arg.ctor: CtorAccess.MemberSuper\n2 warnings\n");
        fixture("CtorAccess.java",
                "\n\n\n\n\n\n\nimport java.io.*;\n\nclass CtorAccess {\n    public CtorAccess(int i) {}\n\n    // Cannot by accessed by SerialSubclass\n    private CtorAccess(){}\n\n    static class SerialSubclass\n        extends CtorAccess\n        implements Serializable {\n        private static final long serialVersionUID = 42;\n        SerialSubclass() {\n            super(42);\n        }\n    }\n\n    // *not* static\n    class MemberSuper {\n        // Implicit this$0 argument\n        public MemberSuper() {}\n    }\n\n    class SerialMemberSub\n        extends MemberSuper\n        implements Serializable {\n\n        SerialMemberSub(){super();}\n        private static final long serialVersionUID = 42;\n    }\n}\n");
        fixture("empty.out",
                "");
        checkCompile(false, "CtorAccess.out", "-XDrawDiagnostics", "-Xlint:serial", "CtorAccess.java");
        checkCompile(false, "empty.out", "-XDrawDiagnostics", "CtorAccess.java");
    }
}
