import com.sun.management.OperatingSystemMXBean;
import java.lang.management.ManagementFactory;
import java.nio.channels.FileChannel;
import java.nio.file.Path;
import static java.nio.file.StandardOpenOption.*;

public class PlatformResourcesProbe {
    public static void main(String[] args) throws Exception {
        var os = (OperatingSystemMXBean) ManagementFactory.getOperatingSystemMXBean();
        long memory = os.getTotalMemorySize(), free = os.getFreeMemorySize();
        long swap = os.getTotalSwapSpaceSize(), available = os.getFreeSwapSpaceSize();
        System.out.println("memory " + (memory > 0 && 0 <= free && free <= memory));
        System.out.println("swap " + (swap >= 0 && 0 <= available && available <= swap));
        var path = Path.of(args[0], "ranges.bin");
        try (var first = FileChannel.open(path, CREATE, READ, WRITE);
             var second = FileChannel.open(path, READ, WRITE)) {
            try (var left = first.tryLock(0, 8, true);
                 var right = second.tryLock(8, 8, false)) {
                System.out.println("adjacent " + left.isValid() + " " + right.isValid());
            }
            try (var both = second.tryLock(0, 16, false)) {
                System.out.println("reacquired " + both.isValid());
            }
        }
    }
}
