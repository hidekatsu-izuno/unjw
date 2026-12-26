import java.io.*;
import java.nio.file.*;
import java.util.*;
import org.jacoco.core.data.*;
import org.jacoco.core.instr.Instrumenter;
import org.jacoco.core.runtime.OfflineInstrumentationAccessGenerator;

// Build and verification only. The application never links JaCoCo core or ASM.
public final class OfflineTool {
    public static void main(String[] args) throws Exception {
        if ("instrument".equals(args[0])) {
            Instrumenter tool = new Instrumenter(new OfflineInstrumentationAccessGenerator());
            Files.write(Paths.get(args[2]), tool.instrument(Files.readAllBytes(Paths.get(args[1])), "Branches"));
            return;
        }
        if (!"read".equals(args[0])) throw new IllegalArgumentException(args[0]);
        List<String> rows = Files.readAllLines(Paths.get(args[1]));
        if (rows.size() != 2) throw new AssertionError(rows);
        boolean[] previous = null;
        long classId = 0;
        for (int i = 0; i <= rows.size(); i++) {
            boolean shutdown = i == rows.size();
            byte[] bytes = shutdown ? Files.readAllBytes(Paths.get(args[2]))
                                    : Base64.getDecoder().decode(rows.get(i));
            ExecutionDataReader reader = new ExecutionDataReader(new ByteArrayInputStream(bytes));
            ExecutionDataStore store = new ExecutionDataStore();
            List<String> sessions = new ArrayList<>();
            reader.setSessionInfoVisitor(session -> sessions.add(session.getId()));
            reader.setExecutionDataVisitor(store);
            while (reader.read()) {}
            if (!sessions.equals(List.of("fixture"))) throw new AssertionError(sessions);
            if (store.getContents().size() != 1) throw new AssertionError("missing coverage");
            ExecutionData data = store.getContents().iterator().next();
            if (!"Branches".equals(data.getName()) || !data.hasHits()) throw new AssertionError();
            boolean[] hits = data.getProbes();
            if (i == 0) classId = data.getId();
            if (data.getId() != classId) throw new AssertionError("class changed");
            if (i == 1 && Arrays.equals(previous, hits)) throw new AssertionError("missing second branch");
            if (shutdown && !Arrays.equals(previous, hits)) throw new AssertionError("incorrect shutdown data");
            System.out.println(data.getId() + " " + Arrays.toString(hits));
            previous = hits;
        }
    }
}
