// OpenJDK 25 compiler fixture: test/langtools/tools/javac/danglingDocComments/JBangExceptionTest.java
class Compile1d89a5106137Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/danglingDocComments");
        fixture("empty.out",
                "");
        fixture("JBangException1.java",
                "///usr/bin/env jbang \"$0\" \"$@\" ; exit $?\n// /nodynamiccopyright/\n\n/** A class comment */\npublic class JBangException1 {\n\n    /**\n     * A method comment\n     *\n     * @param args a parameter comment\n     */\n    public static void main(String[] args) {\n        if (args.length == 0) {\n            System.out.println(\"Hello World!\");\n        } else {\n            System.out.println(\"Hello \" + args[0]);\n        }\n    }\n}");
        fixture("JBangException2.java",
                "/** /usr/bin/env jbang \"$0\" \"$@\" ; exit $? */\n// /nodynamiccopyright/\n\n/** A class comment */\npublic class JBangException2 {\n\n    /**\n     * A method comment\n     *\n     * @param args a parameter comment\n     */\n    public static void main(String[] args) {\n        if (args.length == 0) {\n            System.out.println(\"Hello World!\");\n        } else {\n            System.out.println(\"Hello \" + args[0]);\n        }\n    }\n}");
        fixture("JBangException2.enabled.out",
                "JBangException2.java:1:1: compiler.warn.dangling.doc.comment\n1 warning\n");
        fixture("JBangException3.java",
                "/// A\n///  multiline\n///   dangling\n///    comment\n// /nodynamiccopyright/\n\n/** A class comment */\npublic class JBangException3 {\n\n    /**\n     * A method comment\n     *\n     * @param args a parameter comment\n     */\n    public static void main(String[] args) {\n        if (args.length == 0) {\n            System.out.println(\"Hello World!\");\n        } else {\n            System.out.println(\"Hello \" + args[0]);\n        }\n    }\n}");
        fixture("JBangException3.enabled.out",
                "JBangException3.java:1:1: compiler.warn.dangling.doc.comment\n1 warning\n");
        checkCompile(false, "empty.out", "-XDrawDiagnostics", "JBangException1.java");
        checkCompile(false, "empty.out", "-XDrawDiagnostics", "-Xlint:dangling-doc-comments", "JBangException1.java");
        checkCompile(false, "empty.out", "-XDrawDiagnostics", "JBangException2.java");
        checkCompile(false, "JBangException2.enabled.out", "-XDrawDiagnostics", "-Xlint:dangling-doc-comments", "JBangException2.java");
        checkCompile(false, "empty.out", "-XDrawDiagnostics", "JBangException3.java");
        checkCompile(false, "JBangException3.enabled.out", "-XDrawDiagnostics", "-Xlint:dangling-doc-comments", "JBangException3.java");
    }
}
