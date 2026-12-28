// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lint/NoWarn.java
class Compile240bcfc4a0edTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lint");
        fixture("NoWarn1.out",
                "NoWarn.java:16:13: compiler.warn.sun.proprietary: sun.misc.Unsafe\nNoWarn.java:17:32: compiler.warn.diamond.redundant.args\n- compiler.note.unchecked.filename: NoWarn.java\n- compiler.note.unchecked.recompile\n2 warnings\n");
        fixture("NoWarn.java",
                "\n\n\n\n\n\n\n\n\n\n\nimport java.util.*;\nclass NoWarn {\n    Set<?> z = null;                        // Mandatory  Lint  Lint Category   How can it be suppressed?\n                                            // ---------  ----  -------------   -------------------------\n    sun.misc.Unsafe b;                      //    Yes      No        N/A        Not possible\n    Set<String> a = new HashSet<String>();  //    No       No        N/A        \"-nowarn\" only (requires -XDfind=diamond)\n    Set<String> d = (Set<String>)z;         //    Yes      Yes    \"unchecked\"   \"-Xlint:-unchecked\" only\n    int c = 1/0;                            //    No       Yes    \"divzero\"     \"-Xlint:-divzero\" or \"-nowarn\"\n}\n");
        fixture("NoWarn2.out",
                "NoWarn.java:16:13: compiler.warn.sun.proprietary: sun.misc.Unsafe\nNoWarn.java:18:34: compiler.warn.prob.found.req: (compiler.misc.unchecked.cast.to.type), java.util.Set<compiler.misc.type.captureof: 1, ?>, java.util.Set<java.lang.String>\nNoWarn.java:19:15: compiler.warn.div.zero\nNoWarn.java:17:32: compiler.warn.diamond.redundant.args\n4 warnings\n");
        fixture("NoWarn3.out",
                "NoWarn.java:16:13: compiler.warn.sun.proprietary: sun.misc.Unsafe\n- compiler.note.unchecked.filename: NoWarn.java\n- compiler.note.unchecked.recompile\n1 warning\n");
        fixture("NoWarn4.out",
                "NoWarn.java:16:13: compiler.warn.sun.proprietary: sun.misc.Unsafe\nNoWarn.java:18:34: compiler.warn.prob.found.req: (compiler.misc.unchecked.cast.to.type), java.util.Set<compiler.misc.type.captureof: 1, ?>, java.util.Set<java.lang.String>\n2 warnings\n");
        checkCompile(false, "NoWarn1.out", "-XDfind=diamond", "-XDrawDiagnostics", "-Xlint:none", "NoWarn.java");
        checkCompile(false, "NoWarn2.out", "-XDfind=diamond", "-XDrawDiagnostics", "-Xlint:divzero,unchecked", "NoWarn.java");
        checkCompile(false, "NoWarn2.out", "-XDfind=diamond", "-XDrawDiagnostics", "-Xlint:none,divzero,unchecked", "NoWarn.java");
        checkCompile(false, "NoWarn3.out", "-XDfind=diamond", "-XDrawDiagnostics", "-Xlint:none", "-nowarn", "NoWarn.java");
        checkCompile(false, "NoWarn4.out", "-XDfind=diamond", "-XDrawDiagnostics", "-Xlint:divzero,unchecked", "-nowarn", "NoWarn.java");
        checkCompile(false, "NoWarn4.out", "-XDfind=diamond", "-XDrawDiagnostics", "-Xlint:none,divzero,unchecked", "-nowarn", "NoWarn.java");
    }
}
