// OpenJDK 25 compiler fixture: test/langtools/tools/javac/UseEnum.java
class Compilee886a6b7507bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("UseEnum.out",
                "UseEnum.java:19:29: compiler.err.cant.resolve.location: kindname.variable, beast, , , (compiler.misc.location: kindname.class, UseEnum, null)\n1 error\n");
        fixture("UseEnum.java",
                "\n\n\n\n\n\n\n\nimport static java.lang.System.out;\n\nclass UseEnum {\n    enum Animal {cat, dog, bird, fish};\n    public static void meth() {\n        Animal pet;\n\n        pet = Animal.cat;\n        out.println(pet);\n\n        for (Animal beast : beast.values())\n            out.println(pet);\n    }\n}\n");
        checkCompile(true, "UseEnum.out", "-XDrawDiagnostics", "UseEnum.java");
    }
}
