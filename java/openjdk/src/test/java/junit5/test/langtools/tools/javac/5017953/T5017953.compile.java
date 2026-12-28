// OpenJDK 25 compiler fixture: test/langtools/tools/javac/5017953/T5017953.java
class Compile418218d7b5c2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/5017953");
        fixture("T5017953.out",
                "T5017953.java:13:14: compiler.err.cant.resolve.location: kindname.variable, NonExistentClass, , , (compiler.misc.location: kindname.class, T5017953, null)\nT5017953.java:14:18: compiler.err.cant.resolve.location: kindname.variable, NonExistentClass, , , (compiler.misc.location: kindname.class, T5017953, null)\nT5017953.java:15:14: compiler.err.cant.resolve.location: kindname.variable, NonExistentClass, , , (compiler.misc.location: kindname.class, T5017953, null)\nT5017953.java:16:14: compiler.err.cant.resolve.location: kindname.variable, NonExistentClass, , , (compiler.misc.location: kindname.class, T5017953, null)\nT5017953.java:16:35: compiler.err.cant.resolve.location: kindname.variable, NonExistentClass, , , (compiler.misc.location: kindname.class, T5017953, null)\nT5017953.java:17:14: compiler.err.cant.resolve.location: kindname.variable, NonExistentClass, , , (compiler.misc.location: kindname.class, T5017953, null)\nT5017953.java:18:19: compiler.err.cant.resolve.location: kindname.variable, NonExistentClass, , , (compiler.misc.location: kindname.class, T5017953, null)\n7 errors\n");
        fixture("T5017953.java",
                "\n\n\n\n\n\n\nclass T5017953 {\n\n    int f = 0;\n    void test(int i) {}\n\n    {   test(NonExistentClass.f ++);\n        test(1 + NonExistentClass.f);\n        test(NonExistentClass.f + 1);\n        test(NonExistentClass.f + NonExistentClass.f);\n        test(NonExistentClass.f += 1);\n        test(f += NonExistentClass.f);\n    }\n}\n");
        checkCompile(true, "T5017953.out", "-XDrawDiagnostics", "T5017953.java");
    }
}
