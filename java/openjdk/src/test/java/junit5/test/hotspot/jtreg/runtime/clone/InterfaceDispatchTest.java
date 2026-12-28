import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

class InterfaceDispatchTest {
    @Test
    void abstractCloneIsInaccessible() {
        var error = assertThrows(IllegalAccessError.class,
                () -> AbstractNoClones.test(new AbstractNoClones.C()));
        assertTrue(error.toString().contains("C.clone"));
    }

    @Test
    void concreteCloneWins() {
        assertEquals("In C's clone()", DefaultClone.test(new DefaultClone.C()));
    }

    @Test
    void concreteFinalizeWins() {
        DefaultFinalize.test(new DefaultFinalize.C());
        assertEquals("In C's finalize()", DefaultFinalize.res);
    }

    @Test
    void concreteHashCodeWins() {
        assertEquals(4, DefaultHashCode.test(new DefaultHashCode.C()));
    }

    @Test
    void inaccessibleDefaultClone() {
        var error = assertThrows(IllegalAccessError.class,
                () -> DefaultNoCloneInC.test(new DefaultNoCloneInC.C()));
        assertTrue(error.toString().contains("C.clone"));
    }

    @Test
    void localCloneDoesNotDeclareAnInterfaceMethod() {
        var error = assertThrows(NoSuchMethodError.class,
                () -> LocalClone.test(new LocalClone.C()));
        assertTrue(error.toString().contains("I2.clone"));
    }

    @Test
    void noCloneMethod() {
        var error = assertThrows(NoSuchMethodError.class,
                () -> NoClones.test(new NoClones.C()));
        assertTrue(error.toString().contains("I2.clone"));
    }
}
