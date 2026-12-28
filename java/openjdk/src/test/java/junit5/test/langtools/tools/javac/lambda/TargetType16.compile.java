// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType16.java
class Compile02903b5fb36eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType16.java",
                "\n\n\n\n\n\n\n\nclass TargetType16 {\n\n    interface SAM1 {\n        void m1();\n    }\n\n    interface SAM2<X> {\n        X m2();\n    }\n\n    static void m(SAM1 s1) { }\n    static <T> void m(SAM2<T> s2) { }\n\n    public static void main(String[] args) {\n        m(() -> { throw new AssertionError(); }); // prefer SAM2\n    }\n}\n");
        checkCompile(false, null, "TargetType16.java");
    }
}
