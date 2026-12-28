// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/VoidCompatibility.java
class Compile795fb7e3e6b1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("VoidCompatibility.java",
                "\n\n\n\n\n\n\nclass VoidCompatibility {\n\n    interface Runnable { void run(); } //1\n    interface Thunk<T> { T get(); } //2\n\n    void schedule(Runnable r) { }\n    void schedule(Thunk<?> t) { }\n\n    void test() {\n        schedule(() -> System.setProperty(\"done\", \"true\")); //non-void most specific\n        schedule(() -> { System.setProperty(\"done\", \"true\"); }); //1\n        schedule(() -> { return System.setProperty(\"done\", \"true\"); }); //2\n        schedule(() -> System.out.println(\"done\")); //1\n        schedule(() -> { System.out.println(\"done\"); }); //1\n        schedule(Thread::yield); //1\n        schedule(Thread::getAllStackTraces); //non-void most specific\n        schedule(Thread::interrupted); //1 (most specific)\n    }\n}\n");
        checkCompile(false, null, "VoidCompatibility.java");
    }
}
