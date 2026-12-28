// OpenJDK 25 compiler fixture: test/langtools/tools/javac/InnerNamedConstant_2.java
class Compilee25513d170cbTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("InnerNamedConstant_2_A.out",
                "InnerNamedConstant_2.java:23:20: compiler.err.icls.cant.have.static.decl: InnerNamedConstant_2.Inner2\nInnerNamedConstant_2.java:24:29: compiler.err.icls.cant.have.static.decl: InnerNamedConstant_2.Inner2\nInnerNamedConstant_2.java:26:13: compiler.err.cant.assign.val.to.var: static final, z\nInnerNamedConstant_2.java:35:26: compiler.err.icls.cant.have.static.decl: InnerNamedConstant_2.Inner3\n4 errors\n");
        fixture("InnerNamedConstant_2.java",
                "\n\n\n\n\n\n\n\n\n\npublic class InnerNamedConstant_2 {\n\n    static class Inner1 {\n        static int x = 1;                  // OK - class is top-level\n        static final int y = x * 5;        // OK - class is top-level\n        static final String z;             // OK - class is top-level\n        static {\n            z = \"foobar\";\n        }\n    }\n\n    class Inner2 {\n        static int x = 1;                  // ERROR - static not final\n        static final String z;             // ERROR - static blank final\n        {\n            z = \"foobar\";                  // Error may be reported here. See 4278961.\n        }\n    }\n\n    // This case must go in a separate class, as otherwise the detection\n    // of the error is suppressed as a result of recovery from the other\n    // errors.\n\n    class Inner3 {\n        static final int y = Inner1.x * 5; // ERROR - initializer not constant\n    }\n\n}\n");
        fixture("InnerNamedConstant_2_B.out",
                "InnerNamedConstant_2.java:26:13: compiler.err.cant.assign.val.to.var: static final, z\n1 error\n");
        checkCompile(true, "InnerNamedConstant_2_A.out", "-XDrawDiagnostics", "--release", "15", "InnerNamedConstant_2.java");
        checkCompile(true, "InnerNamedConstant_2_B.out", "-XDrawDiagnostics", "InnerNamedConstant_2.java");
    }
}
