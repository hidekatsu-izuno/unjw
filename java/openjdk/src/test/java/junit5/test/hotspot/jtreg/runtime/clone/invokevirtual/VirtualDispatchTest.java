import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

class VirtualDispatchTest {
    @Test
    void localClone() {
        assertEquals("In HasLocalClone's clone()", HasLocalClone.test(new HasLocalClone()));
    }

    @Test
    void inheritedClone() {
        assertInstanceOf(NoLocalClone.class, NoLocalClone.test(new NoLocalClone()));
    }

    @Test
    void abstractInterfaceClone() {
        assertInstanceOf(NoLocalCloneAbstr.class, NoLocalCloneAbstr.test(new NoLocalCloneAbstr()));
    }
}
