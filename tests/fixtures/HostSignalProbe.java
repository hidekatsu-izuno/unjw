import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import sun.misc.Signal;
import sun.misc.SignalHandler;

// The test driver sends a real signal only after a handler is installed.
public final class HostSignalProbe {
    private static final class Receiver implements SignalHandler {
        final CountDownLatch done = new CountDownLatch(1);
        volatile Signal signal;
        Thread worker;

        public void handle(Signal received) {
            worker = Thread.currentThread();
            signal = received;
            done.countDown();
        }

        void await(Signal expected, boolean spin) throws Exception {
            System.out.println("ready " + expected.getName());
            System.out.flush();
            if (spin) {
                long deadline = System.nanoTime() + 10_000_000_000L;
                int i = 0;
                while (signal == null) {
                    if ((++i & 65535) == 0 && System.nanoTime() - deadline >= 0)
                        throw new AssertionError("missing in loop " + expected);
                }
            }
            if (!done.await(10, TimeUnit.SECONDS)) throw new AssertionError("missing " + expected);
            if (signal != expected || worker == Thread.currentThread() || !worker.isDaemon())
                throw new AssertionError("incorrect delivery " + expected);
            System.out.println("received " + signal);
        }
    }

    public static void main(String[] args) throws Exception {
        if (args.length == 0) {
            // Inspect registration only. Never send a reserved signal.
            for (String name : new String[]{
                    "HUP", "INT", "QUIT", "ILL", "TRAP", "ABRT", "BUS", "FPE", "KILL",
                    "SEGV", "USR2", "PIPE", "ALRM", "TERM", "STKFLT", "CHLD", "CONT", "STOP",
                    "TSTP", "TTIN", "TTOU", "URG", "XCPU", "XFSZ", "VTALRM", "PROF", "WINCH",
                    "IO", "PWR", "SYS", "CLD", "POLL", "USR1"}) {
                Signal signal = new Signal(name);
                try {
                    SignalHandler saved = Signal.handle(signal, received -> { throw new AssertionError(received); });
                    Signal.handle(signal, saved);
                    System.out.println("accepted " + name + " " + signal.getNumber());
                } catch (IllegalArgumentException expected) {
                    System.out.println("reserved " + name + " " + expected.getMessage());
                }
            }
            return;
        }
        for (String name : new String[]{"USR1", "USR2"}) {
            Signal signal = new Signal(name);
            Receiver first = new Receiver();
            Receiver second = new Receiver();
            SignalHandler previous = Signal.handle(signal, first);
            try {
                first.await(signal, false);
                if (Signal.handle(signal, second) != first) throw new AssertionError("handler");
                second.await(signal, true);
                if (first.worker == second.worker) throw new AssertionError("worker reused");
                if (Signal.handle(signal, SignalHandler.SIG_IGN) != second)
                    throw new AssertionError("ignore");
            } finally {
                Signal.handle(signal, previous);
            }
        }
    }
}
