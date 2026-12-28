// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/EffectivelyFinalThrows.java
class Compilee655e9a89017Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("EffectivelyFinalThrows.java",
                "\n\n\n\n\n\n\nclass EffectivelyFinalThrows {\n    interface SAM<E extends Throwable> {\n        public void t() throws E;\n    }\n    <E extends Throwable> void test(SAM<E> s) throws E {\n        s.t();\n    }\n    void test2(SAM<Checked> s) throws Checked {\n        test(() -> {\n            try {\n                s.t();\n            } catch (Throwable t) {\n                throw t;\n            }\n        });\n    }\n    static class Checked extends Exception {}\n}\n");
        checkCompile(false, null, "EffectivelyFinalThrows.java");
    }
}
