// OpenJDK 25 compiler fixture: test/langtools/tools/javac/modules/InvalidModuleDirective/module-info.java
class Compile7cd792343bdbTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/modules/InvalidModuleDirective");
        fixture("moduleinfo.out",
                "module-info.java:10:3: compiler.err.invalid.module.directive\n1 error\n");
        fixture("module-info.java",
                "\n\n\n\n\n\n\nmodule java.transaction {\n  requires java.base;\n  resuires javax.interceptor.javax.interceptor.api;\n  requires transitive javax.enterprise.cdi.api;\n  requires transitive java.sql;\n  requires transitive java.rmi;\n  export javax.transaction;\n}\n");
        checkCompile(true, "moduleinfo.out", "-XDrawDiagnostics", "module-info.java");
    }
}
