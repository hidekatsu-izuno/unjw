import java.io.File;
import java.io.IOException;
import java.lang.ProcessBuilder.Redirect;

public class ProcessRedirectProbe {
    public static void main(String[] args) throws Exception {
        if (args.length > 0) {
            try {
                new ProcessBuilder("cat").redirectOutput(new File(args[0])).start();
                throw new AssertionError("unauthorized output");
            } catch (IOException expected) {
                System.out.println("denied");
            }
            return;
        }
        for (Redirect.Type t : Redirect.Type.values()) {
            System.out.println(t.name() + "=" + t.ordinal() + "/" + (Redirect.Type.valueOf(t.name()) == t));
        }
        File input = new File("input");
        File output = new File("output");
        File errors = new File("errors");
        Redirect read = Redirect.from(input);
        Redirect write = Redirect.to(output);
        Redirect append = Redirect.appendTo(output);
        System.out.println(read + "/" + write + "/" + append);
        System.out.println(read.type() + "/" + append.type() + "/" + write.type());
        System.out.println(Redirect.PIPE.file() == null);
        System.out.println(read.file() == input);
        System.out.println(write.equals(Redirect.to(new File("output"))));
        System.out.println(write.equals(append));
        System.out.println(write.hashCode() == output.hashCode());
        ProcessBuilder pb = new ProcessBuilder("cat");
        System.out.println(pb.redirectInput() == Redirect.PIPE);
        System.out.println(pb.redirectOutput() == Redirect.PIPE);
        System.out.println(pb.redirectError() == Redirect.PIPE);
        System.out.println(pb.redirectErrorStream());
        try { pb.redirectInput(write); } catch (IllegalArgumentException ex) { System.out.println(ex.getMessage()); }
        try { pb.redirectOutput(read); } catch (IllegalArgumentException ex) { System.out.println(ex.getMessage()); }
        try { pb.redirectError(read); } catch (IllegalArgumentException ex) { System.out.println(ex.getMessage()); }
        try { pb.redirectError((File) null); } catch (NullPointerException ex) { System.out.println("null"); }
        Process copy = pb.redirectInput(input).redirectOutput(write).redirectError(errors).start();
        System.out.println(copy.waitFor() + "/" + copy.getInputStream().read() + "/" + copy.getErrorStream().read());
        System.out.println(pb.redirectOutput() == write);
        System.out.println(pb.redirectInput().equals(read));
        System.out.println(pb.redirectError().equals(Redirect.to(errors)));
        System.out.println(pb.redirectOutput(append).start().waitFor());
        ProcessBuilder helper = new ProcessBuilder("emit");
        Process streams = helper.redirectOutput(new File("out")).redirectError(Redirect.to(errors)).start();
        System.out.println(streams.waitFor());
        Process merged = helper.redirectOutput(Redirect.PIPE).redirectError(Redirect.PIPE)
            .redirectErrorStream(true).start();
        System.out.println(helper.redirectErrorStream());
        System.out.println(merged.waitFor() + "/" + merged.getErrorStream().read());
        for (int n; (n = merged.getInputStream().read()) != -1;) System.out.print((char)n);
        System.out.println();
        File combined = new File("combined");
        System.out.println(helper.redirectOutput(combined).start().waitFor());
        System.out.println(helper.redirectOutput(Redirect.appendTo(combined)).start().waitFor());
        System.out.println(helper.inheritIO() == helper);
        System.out.println(helper.redirectInput() == Redirect.INHERIT);
        System.out.println(helper.redirectOutput() == Redirect.INHERIT);
        System.out.println(helper.redirectError() == Redirect.INHERIT);
    }
}
