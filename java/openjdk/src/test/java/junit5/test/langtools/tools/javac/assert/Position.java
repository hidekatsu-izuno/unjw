/*
 * @test  /nodynamiccopyright/
 * @bug 4469737
 * @summary Verify the source position for assertions.
 * @author gafter
 */


public class Position {
    @org.junit.jupiter.api.Test
    void regression1() throws Throwable {
        String[] args = {};
        Position.class.getClassLoader().setClassAssertionStatus("U", true);
        new U().main();
    }
}


class U {
    @org.junit.jupiter.api.Test
    void regression1() throws Throwable {
        try {
            assert false; // line 20
        } catch (Throwable t) {
            if (t.getStackTrace()[0].getLineNumber() == 20) {
                return; // passed
            }
        }
        throw new Error("failed 4469737");
    }
}
