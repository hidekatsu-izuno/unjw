import java.io.IOException;

public class ProcessPermissions {
    public static void main(String[] args) throws Exception {
        for (String command : args) {
            try {
                Process child = new ProcessBuilder(command).start();
                System.out.println(child.waitFor());
            } catch (IOException denied) {
                System.out.println("denied");
            }
        }
    }
}
