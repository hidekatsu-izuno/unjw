// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/MaxDiagsRecompile.java
class Compilec0c3dc00e71dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings");
        fixture("MaxDiagsRecompile.max1.out",
                "MaxDiagsRecompile.java:9:3: compiler.err.cant.resolve.location: kindname.class, NoSuchSymbol1, , , (compiler.misc.location: kindname.class, MaxDiagsRecompile, null)\n1 error\nonly showing the first 1 errors, of 4 total; use -Xmaxerrs if you would like to see more\n");
        fixture("MaxDiagsRecompile.java",
                "\n\n\n\n\n\npublic class MaxDiagsRecompile {\n\n  NoSuchSymbol1 f1;\n  NoSuchSymbol2 f2;\n  NoSuchSymbol3 f3;\n  NoSuchSymbol4 f4;\n}\n");
        fixture("MaxDiagsRecompile.all.out",
                "MaxDiagsRecompile.java:9:3: compiler.err.cant.resolve.location: kindname.class, NoSuchSymbol1, , , (compiler.misc.location: kindname.class, MaxDiagsRecompile, null)\nMaxDiagsRecompile.java:10:3: compiler.err.cant.resolve.location: kindname.class, NoSuchSymbol2, , , (compiler.misc.location: kindname.class, MaxDiagsRecompile, null)\nMaxDiagsRecompile.java:11:3: compiler.err.cant.resolve.location: kindname.class, NoSuchSymbol3, , , (compiler.misc.location: kindname.class, MaxDiagsRecompile, null)\nMaxDiagsRecompile.java:12:3: compiler.err.cant.resolve.location: kindname.class, NoSuchSymbol4, , , (compiler.misc.location: kindname.class, MaxDiagsRecompile, null)\n4 errors");
        fixture("suppress/pack/package-info.java", "/* /nodynamiccopyright/ */\n@DeprecatedClass\npackage pack;\n\nimport pack.DeprecatedClass;\n");
        checkCompile(true, "MaxDiagsRecompile.max1.out", "-XDrawDiagnostics", "-Xmaxerrs", "1", "MaxDiagsRecompile.java");
        checkCompile(true, "MaxDiagsRecompile.all.out", "-XDrawDiagnostics", "-Xmaxerrs", "4", "MaxDiagsRecompile.java");
    }
}
