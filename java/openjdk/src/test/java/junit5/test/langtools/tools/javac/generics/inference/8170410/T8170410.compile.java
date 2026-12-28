// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/8170410/T8170410.java
class Compile3964c1c584d5Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/8170410");
        fixture("T8170410.java",
                "\n\n\n\n\n\n\nclass T8170410 {\n    interface CheckedSupplier<T extends Throwable, R> {\n        R get() throws T;\n    }\n\n    static <T extends Throwable, R> CheckedSupplier<T, R> checked(CheckedSupplier<T, R> checkedSupplier) {\n        return checkedSupplier;\n    }\n\n    static void test() {\n        checked(() -> null).get();\n        checked(T8170410::m).get();\n    }\n\n    static String m() { return \"\"; }\n}\n");
        checkCompile(false, null, "T8170410.java");
    }
}
