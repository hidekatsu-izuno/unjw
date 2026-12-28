// OpenJDK 25 compiler fixture: test/langtools/tools/javac/8264258/MisleadingNonExistentPathError.java
class Compileaf2e900f6f0bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/8264258");
        fixture("MisleadingNonExistentPathError.out",
                "MisleadingNonExistentPathError.java:13:31: compiler.err.cant.resolve.location: kindname.class, NotFound, , , (compiler.misc.location: kindname.package, knownpkg, null)\nMisleadingNonExistentPathError.java:16:32: compiler.err.cant.resolve.location: kindname.class, NotFound, , , (compiler.misc.location: kindname.package, java.lang, null)\nMisleadingNonExistentPathError.java:19:33: compiler.err.doesnt.exist: unknownpkg\nMisleadingNonExistentPathError.java:22:27: compiler.err.cant.resolve.location: kindname.class, NotFound, , , (compiler.misc.location: kindname.package, java, null)\nMisleadingNonExistentPathError.java:25:29: compiler.err.cant.resolve.location: kindname.class, lang, , , (compiler.misc.location: kindname.package, java, null)\n5 errors\n");
        fixture("MisleadingNonExistentPathError.java",
                "\n\n\n\n\n\npackage knownpkg;\n\npublic class MisleadingNonExistentPathError {\n\n    void classNotFound() {\n        // Not found, but in an existing package\n        Class<?> c1 = knownpkg.NotFound.class;\n\n        // Not found, but in a (system) package which exists and is in scope\n        Class<?> c2 = java.lang.NotFound.class;\n\n        // Not found, on a genuinely unknown package\n        Class<?> c3 = unknownpkg.NotFound.class;\n\n        // Not found, but in the 'java' package which is in scope as per JLS 6.3 and observable as per JLS 7.4.3\n        Class<?> c4 = java.NotFound.class;\n\n        // Not found, but in a (system) package which exists and is in scope\n        Object c5 = new java.lang();\n    }\n}\n");
        checkCompile(true, "MisleadingNonExistentPathError.out", "-XDrawDiagnostics", "MisleadingNonExistentPathError.java");
    }
}
