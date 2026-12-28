// JDK 25. Add timing to temporary copies of three classes, leaving the
// installed Tomcat jar, executor, WAR and throughput trials unchanged.
import java.lang.classfile.*;
import java.lang.classfile.instruction.*;
import java.lang.constant.*;
import java.lang.management.*;
import java.nio.file.*;

import static java.lang.constant.ConstantDescs.*;

public final class TomcatPhases {
    private static final ThreadMXBean CPU = ManagementFactory.getThreadMXBean();
    private static final ThreadLocal<TomcatPhases> CURRENT = ThreadLocal.withInitial(TomcatPhases::new);
    private static final long[][] samples = new long[65536][8];
    private static int count;
    static {
        Runtime.getRuntime().addShutdownHook(new Thread(() -> {
            for (int i = 0; i < count; i++) {
                long[] v = samples[i];
                System.err.println("tomcat phases " + v[0] + " " + v[1] + " " + v[2] + " "
                        + v[3] + " " + v[4] + " " + v[5] + " " + v[6] + " " + v[7]);
            }
        }));
    }
    private long delay, start, enter, exit, cpuStart, cpuEnter, cpuExit;

    public static void begin(long queued) {
        var state = CURRENT.get();
        state.start = System.nanoTime();
        state.delay = state.start - queued;
        state.enter = state.exit = 0;
        state.cpuStart = CPU.getCurrentThreadCpuTime();
    }

    public static void enter() {
        var state = CURRENT.get();
        state.enter = System.nanoTime();
        state.cpuEnter = CPU.getCurrentThreadCpuTime();
    }

    public static void exit() {
        var state = CURRENT.get();
        state.cpuExit = CPU.getCurrentThreadCpuTime();
        state.exit = System.nanoTime();
    }

    public static void finish() {
        var s = CURRENT.get();
        if (s.exit == 0) return; // EOF and partial reads
        long cpuEnd = CPU.getCurrentThreadCpuTime();
        long end = System.nanoTime();
        synchronized (samples) {
            if (count < samples.length) {
                long[] row = samples[count++];
                row[0] = s.delay;
                row[1] = s.enter - s.start;
                row[2] = s.exit - s.enter;
                row[3] = end - s.exit;
                row[4] = s.cpuEnter - s.cpuStart;
                row[5] = s.cpuExit - s.cpuEnter;
                row[6] = cpuEnd - s.cpuExit;
                // Linux HotSpot nanoTime and the loopback client use CLOCK_MONOTONIC.
                row[7] = s.enter;
            }
        }
        // Http11Processor may immediately parse another request without
        // going back to the poller. It has no executor wait of its own.
        s.delay = -1;
        s.enter = s.exit = 0;
        s.start = System.nanoTime();
        s.cpuStart = CPU.getCurrentThreadCpuTime();
    }

    public static void main(String[] args) throws Exception {
        var cf = ClassFile.of();
        var hooks = ClassDesc.of("TomcatPhases");
        for (String name : new String[]{"org/apache/tomcat/util/net/SocketProcessorBase",
                                        "org/apache/coyote/http11/Http11Processor",
                                        "org/apache/catalina/core/ApplicationFilterChain"}) {
            var output = Path.of(args[0], name + ".class");
            Files.createDirectories(output.getParent());
            try (var input = ClassLoader.getSystemResourceAsStream(name + ".class")) {
                var model = cf.parse(input.readAllBytes());
                var owner = model.thisClass().asSymbol();
                boolean socket = name.endsWith("SocketProcessorBase");
                var bytes = cf.transformClass(model, (builder, element) -> {
                    if (element instanceof MethodModel method && socket && method.methodName().equalsString("reset")) {
                        builder.withField("benchQueued", CD_long, ClassFile.ACC_PRIVATE);
                        builder.transformMethod(method, MethodTransform.transformingCode((b, e) -> {
                            if (e instanceof ReturnInstruction) {
                                b.aload(0).invokestatic(ClassDesc.of("java.lang.System"), "nanoTime", MethodTypeDesc.of(CD_long))
                                    .putfield(owner, "benchQueued", CD_long);
                            }
                            b.with(e);
                        }));
                    } else if (element instanceof MethodModel method && socket && method.methodName().equalsString("run")) {
                        builder.transformMethod(method, MethodTransform.transformingCode(new CodeTransform() {
                            public void atStart(CodeBuilder b) {
                                b.aload(0).getfield(owner, "benchQueued", CD_long)
                                    .invokestatic(hooks, "begin", MethodTypeDesc.of(CD_void, CD_long));
                            }
                            public void accept(CodeBuilder b, CodeElement e) {
                                b.with(e);
                            }
                        }));
                    } else if (element instanceof MethodModel method && name.endsWith("Http11Processor")
                            && method.methodName().equalsString("service")) {
                        builder.transformMethod(method, MethodTransform.transformingCode((b, e) -> {
                            b.with(e);
                            if (e instanceof InvokeInstruction call && call.name().equalsString("endRequest")
                                    && call.owner().asSymbol().equals(owner)) {
                                b.invokestatic(hooks, "finish", MethodTypeDesc.of(CD_void));
                            }
                        }));
                    } else if (element instanceof MethodModel method && !socket && method.methodName().equalsString("doFilter")) {
                        builder.transformMethod(method, MethodTransform.transformingCode((b, e) -> {
                            if (e instanceof InvokeInstruction call && call.name().equalsString("service")) {
                                b.invokestatic(hooks, "enter", MethodTypeDesc.of(CD_void)).with(e).invokestatic(hooks, "exit", MethodTypeDesc.of(CD_void));
                            } else b.with(e);
                        }));
                    } else builder.with(element);
                });
                Files.write(output, bytes);
            }
        }
    }
}
