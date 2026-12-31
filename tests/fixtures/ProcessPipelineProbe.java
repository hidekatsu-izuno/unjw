import java.io.File;
import java.io.IOException;
import java.lang.ProcessBuilder.Redirect;
import java.util.List;

public class ProcessPipelineProbe {
    static ProcessBuilder cat() { return new ProcessBuilder("cat"); }
    static void invalid(List<ProcessBuilder> builders) throws Exception {
        try {
            ProcessBuilder.startPipeline(builders);
            throw new AssertionError("invalid pipeline");
        } catch (IllegalArgumentException e) {
            System.out.println(e.getMessage());
        } catch (IOException e) {
            System.out.println("launch failed: " + (e.getCause() instanceof IOException));
        }
    }
    public static void main(String[] args) throws Exception {
        System.out.println(ProcessBuilder.startPipeline(List.of()).size());
        List<Process> one = ProcessBuilder.startPipeline(List.of(cat()));
        one.get(0).getOutputStream().close();
        System.out.println(one.get(0).waitFor());
        ProcessBuilder first = cat().redirectInput(new File("data"));
        first.environment().clear();
        ProcessBuilder middle = new ProcessBuilder("tr", "ab", "xy");
        ProcessBuilder last = cat().redirectOutput(new File("result"));
        List<Process> stages = ProcessBuilder.startPipeline(List.of(first, middle, last));
        System.out.println(stages.size());
        System.out.println(first.redirectOutput() == middle.redirectInput());
        System.out.println(middle.redirectOutput().type());
        System.out.println(stages.get(0).getInputStream().read());
        System.out.println(stages.get(1).getInputStream().read());
        try { stages.get(1).getOutputStream().write(42); }
        catch (IOException expected) { System.out.println("closed"); }
        for (Process stage : stages) System.out.println(stage.waitFor());
        List<Process> input = ProcessBuilder.startPipeline(List.of(cat(), cat()));
        input.get(0).getOutputStream().write(97);
        input.get(0).getOutputStream().close();
        System.out.println(input.get(1).getInputStream().read());
        for (Process stage : input) System.out.println(stage.waitFor());
        invalid(List.of(cat().redirectOutput(Redirect.INHERIT), cat()));
        invalid(List.of(cat(), cat().redirectInput(Redirect.INHERIT)));
        invalid(List.of(cat(), cat(), new ProcessBuilder("missing-unjw-test-program")));
        System.out.println(ProcessHandle.current().children().count());
        // A failed launch must leave the next pipeline usable.
        List<Process> retry = ProcessBuilder.startPipeline(List.of(
            new ProcessBuilder("emit").redirectErrorStream(true), cat()));
        System.out.println(new String(retry.get(1).getInputStream().readAllBytes(), "UTF-8"));
        for (Process stage : retry) System.out.println(stage.waitFor());
        System.out.println(ProcessHandle.current().children().count());
    }
}
