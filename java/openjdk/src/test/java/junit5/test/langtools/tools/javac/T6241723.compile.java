// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T6241723.java
class Compiled142bd51a058Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T6241723.out",
                "T6241723.java:21:5: compiler.warn.has.been.deprecated: A1, compiler.misc.unnamed.package\nT6241723.java:23:7: compiler.warn.has.been.deprecated: A2.A21, A2\nT6241723.java:26:5: compiler.warn.has.been.deprecated: Z1, compiler.misc.unnamed.package\nT6241723.java:28:7: compiler.warn.has.been.deprecated: Z2.Z21, Z2\n- compiler.err.warnings.and.werror\n1 error\n4 warnings\n");
        fixture("T6241723.java",
                "\n\n\n\n\n\n\n@Deprecated class A1\n{\n}\n\nclass A2\n{\n    @Deprecated\n        static class A21 { }\n}\n\n\npublic class T6241723 {\n    // references to earlier classes\n    A1 a1;      // warning\n    A2 a2;      // OK\n    A2.A21 a21; // warning\n\n    // forward references to classes not yet seen\n    Z1 z1;      // warning\n    Z2 z2;      // OK\n    Z2.Z21 z21; // warning\n}\n\n\n\n@Deprecated class Z1\n{\n}\n\nclass Z2\n{\n    @Deprecated\n        static class Z21 { }\n}\n");
        checkCompile(true, "T6241723.out", "-XDrawDiagnostics", "-Xlint:deprecation", "-Werror", "T6241723.java");
    }
}
