// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/8021567/T8021567.java
class Compile322566fb8b64Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/8021567");
        fixture("T8021567.out",
                "T8021567.java:21:9: compiler.err.ref.ambiguous: m, kindname.method, m(T8021567.I_byte), T8021567, kindname.method, m(T8021567.I_char), T8021567\n1 error\n");
        fixture("T8021567.java",
                "\n\n\n\n\n\n\nclass T8021567 {\n\n    interface I_int { int m(); }\n\n    interface I_char { char m(); }\n\n    interface I_byte { byte m(); }\n\n    void m(I_byte b) { }\n    void m(I_char b) { }\n    void m(I_int b) { }\n\n    void test() {\n        m(() -> 1); //ambiguous\n        m(() -> 256); //ok - only method(I_int) applicable\n        m(() -> { int i = 1; return i; }); //ok - only method(I_int) applicable\n        m(() -> { int i = 256; return i; }); //ok - only method(I_int) applicable\n    }\n}\n");
        checkCompile(true, "T8021567.out", "-XDrawDiagnostics", "T8021567.java");
    }
}
