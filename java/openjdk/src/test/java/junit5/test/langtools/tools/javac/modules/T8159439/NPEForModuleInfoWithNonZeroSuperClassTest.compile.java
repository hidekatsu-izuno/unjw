// OpenJDK 25 compiler fixture: test/langtools/tools/javac/modules/T8159439/NPEForModuleInfoWithNonZeroSuperClassTest.java
class Compile1cf6a5fd3337Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/modules/T8159439");
        fixture("NPEForModuleInfoWithNonZeroSuperClassTest.out",
                "- compiler.err.cant.access: <error>.module-info, (compiler.misc.bad.class.file.header: module-info.class, (compiler.misc.bad.const.pool.index: module-info.class, 15, 10))\n1 error\n");
        fixture("NPEForModuleInfoWithNonZeroSuperClassTest.java",
                "\n\n\n\n\n\n\n\nclass NPEForModuleInfoWithNonZeroSuperClassTest {}\n");
        checkCompile(true, "NPEForModuleInfoWithNonZeroSuperClassTest.out", "-XDrawDiagnostics", "NPEForModuleInfoWithNonZeroSuperClassTest.java");
    }
}
