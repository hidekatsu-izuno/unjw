// OpenJDK 25 compiler fixture: test/langtools/tools/javac/classreader/8219810/BadFieldFlagsTest.java
class Compilee4768cd4739eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/classreader/8219810");
        fixture("BadFieldFlagsTest.out",
                "BadFieldFlagsTest.java:10:32: compiler.err.cant.access: BadFieldFlags, (compiler.misc.bad.class.file.header: BadFieldFlags.class, (compiler.misc.illegal.flag.combo: private protected, field, my_field))\n1 error\n");
        fixture("BadFieldFlagsTest.java",
                "\n\n\n\n\n\n\npublic class BadFieldFlagsTest {\n    {\n        System.out.println(new BadFieldFlags().my_field);\n    }\n}\n");
        fixture("BadFieldFlags.jcod", "//\n//  class BadFieldFlags {\n//      protected int my_field;\n//  }\n//\nclass BadFieldFlags {\n  0xCAFEBABE;\n  0; // minor version\n  63; // version\n  [] { // Constant Pool\n    ; // first element is empty\n    Method #2 #3; // #1\n    class #4; // #2\n    NameAndType #5 #6; // #3\n    Utf8 \"java/lang/Object\"; // #4\n    Utf8 \"<init>\"; // #5\n    Utf8 \"()V\"; // #6\n    class #8; // #7\n    Utf8 \"BadFieldFlags\"; // #8\n    Utf8 \"my_field\"; // #9\n    Utf8 \"I\"; // #10\n    Utf8 \"Code\"; // #11\n    Utf8 \"LineNumberTable\"; // #12\n    Utf8 \"SourceFile\"; // #13\n    Utf8 \"BadFieldFlags.java\"; // #14\n  } // Constant Pool\n\n  0x0020; // access\n  #7;// this_cpx\n  #2;// super_cpx\n\n  [] { // Interfaces\n  } // Interfaces\n\n  [] { // Fields\n    {  // field\n      0x0006; // access *** SHOULD BE 0x0004 ***\n      #9; // name_index\n      #10; // descriptor_index\n      [] { // Attributes\n      } // Attributes\n    }\n  } // Fields\n\n  [] { // Methods\n    {  // method\n      0x0000; // access\n      #5; // name_index\n      #6; // descriptor_index\n      [] { // Attributes\n        Attr(#11) { // Code\n          1; // max_stack\n          1; // max_locals\n          Bytes[]{\n            0x2AB70001B1;\n          }\n          [] { // Traps\n          } // end Traps\n          [] { // Attributes\n            Attr(#12) { // LineNumberTable\n              [] { // line_number_table\n                0  1;\n              }\n            } // end LineNumberTable\n          } // Attributes\n        } // end Code\n      } // Attributes\n    }\n  } // Methods\n\n  [] { // Attributes\n    Attr(#13) { // SourceFile\n      #14;\n    } // end SourceFile\n  } // Attributes\n} // end class BadFieldFlags\n");
        assemble("jcoder", "BadFieldFlags.jcod");
        checkCompile(true, "BadFieldFlagsTest.out", "-XDrawDiagnostics", "BadFieldFlagsTest.java");
    }
}
