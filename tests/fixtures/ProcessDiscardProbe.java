import java.io.File;
import java.lang.ProcessBuilder.Redirect;

public class ProcessDiscardProbe {
    public static void main(String[] args) throws Exception {
        System.out.println(Redirect.DISCARD + "/" + Redirect.DISCARD.type() + "/" + Redirect.DISCARD.file());
        System.out.println(Redirect.DISCARD.equals(Redirect.to(new File("/dev/null"))));
        Process child = new ProcessBuilder("emit")
            .redirectOutput(Redirect.DISCARD).redirectError(Redirect.DISCARD).start();
        System.out.println(child.waitFor() + "/" + child.getInputStream().read() + "/" + child.getErrorStream().read());
        Process merged = new ProcessBuilder("emit").redirectOutput(Redirect.DISCARD)
            .redirectErrorStream(true).start();
        System.out.println(merged.waitFor() + "/" + merged.getInputStream().read() + "/" + merged.getErrorStream().read());
        Process inherited = new ProcessBuilder("emit").inheritIO().redirectErrorStream(true).start();
        System.out.println(inherited.waitFor());
    }
}
