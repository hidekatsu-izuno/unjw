import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.assertEquals;

class InnerNameTest {
    @Test
    void inaccessibleSiblingDoesNotPreventNameLookup() throws Exception {
        assertEquals("Foo", Class.forName("com.n.InnerClassesTest$Foo").getSimpleName());
    }
}
