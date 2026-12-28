import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.assertNull;

class BootClassPathTest {
    @Test
    void agentSupportUsesTheBootstrapLoader() throws Exception {
        assertNull(Class.forName("AgentSupport").getClassLoader());
    }
}
