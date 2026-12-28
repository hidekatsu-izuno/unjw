// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/EnumSwitch2.java
class Compiled2276e3b9d36Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("EnumSwitch2.out",
                "EnumSwitch2.java:14:16: compiler.err.enum.label.must.be.unqualified.enum\nEnumSwitch2.java:15:16: compiler.err.enum.label.must.be.unqualified.enum\n2 errors\n");
        fixture("EnumSwitch2.java",
                "\n\n\n\n\n\n\n\nenum E1 { a, b, c, d, e }\n\nclass EnumSwitch2 {\n    void f(E1 e1) {\n        switch (e1) {\n        case E1.a:\n        case E1.d:\n        default:\n            break;\n        }\n    }\n}\n");
        checkCompile(true, "EnumSwitch2.out", "-XDrawDiagnostics", "--release", "20", "EnumSwitch2.java");
    }
}
