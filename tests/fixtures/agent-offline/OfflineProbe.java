import java.util.Base64;
import org.jacoco.agent.rt.RT;

public final class OfflineProbe {
    public static void main(String[] args) throws Exception {
        System.setProperty("jacoco-agent.output", "file");
        System.setProperty("jacoco-agent.destfile", args[0]);
        System.setProperty("jacoco-agent.append", "false");
        System.setProperty("jacoco-agent.sessionid", "fixture");
        System.setProperty("jacoco-agent.dumponexit", "true");
        if (Branches.value(4) != 16) throw new AssertionError();
        snapshot();
        if (Branches.value(-7) != 7) throw new AssertionError();
        snapshot();
    }

    private static void snapshot() {
        System.out.println(Base64.getEncoder().encodeToString(RT.getAgent().getExecutionData(false)));
    }
}

final class Branches {
    static int value(int n) {
        if (n < 0) return -n;
        return n * n;
    }
}
