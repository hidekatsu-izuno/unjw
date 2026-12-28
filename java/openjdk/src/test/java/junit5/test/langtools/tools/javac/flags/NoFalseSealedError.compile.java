// OpenJDK 25 compiler fixture: test/langtools/tools/javac/flags/NoFalseSealedError.java
class Compiledfe0635ccab1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/flags");
        fixture("NoFalseSealedError.java",
                "\n\n\n\n\n\n\n\n\nimport java.lang.ref.WeakReference;\nimport java.util.WeakHashMap;\n\nvoid main(String[] args) {\n    new RequiresIdentity(null) {};\n    new WeakReference<>(null) {};\n    new WeakHashMap<>() {};\n}\n\nstatic class RequiresIdentity {\n    RequiresIdentity(@jdk.internal.RequiresIdentity Object o) {}\n}\n");
        useJavacProcess("java.base/jdk.internal");
        checkCompile(false, null, "NoFalseSealedError.java");
    }
}
