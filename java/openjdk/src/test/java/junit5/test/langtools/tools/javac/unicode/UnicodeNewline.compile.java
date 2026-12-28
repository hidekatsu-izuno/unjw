// OpenJDK 25 compiler fixture: test/langtools/tools/javac/unicode/UnicodeNewline.java
class Compilea3806a01cff3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/unicode");
        fixture("UnicodeNewline.out",
                "UnicodeNewline.java:11: cannot find symbol\n    xyzzy plugh; // error should be HERE\n    ^\n  symbol:   class xyzzy\n  location: class UnicodeNewline\n1 error\n");
        fixture("UnicodeNewline.java",
                "\n\n\n\n\n\n\n\nclass UnicodeNewline {\n    // \\u000a \\u000a \\u000a\n    xyzzy plugh; // error should be HERE\n}\n");
        checkCompile(true, "UnicodeNewline.out", "--diags=layout=%b:%l:%_%m", "UnicodeNewline.java");
    }
}
