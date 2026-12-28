// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T6214885.java
class Compilea2ac5ef188e9Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T6214885a.out",
                "T6214885.java:11 cannot find symbol\n        x = 1;\n        ^\n  symbol:   variable x\n  location: class T6214885\n1 error\n");
        fixture("T6214885.java",
                "\n\n\n\n\n\n\nclass T6214885\n{\n    public void m() {\n        x = 1;\n    }\n}\n");
        fixture("T6214885b.out",
                "T6214885.java:11:9 cannot find symbol\n        x = 1;\n        ^\n  symbol:   variable x\n  location: class T6214885\n1 error\n");
        checkCompile(true, "T6214885a.out", "--diags=layout=%b:%l%_%t%m|%p%m", "T6214885.java");
        checkCompile(true, "T6214885b.out", "--diags=layout=%b:%l:%c%_%t%m|%p%m", "T6214885.java");
    }
}
