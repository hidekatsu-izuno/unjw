/*
 * @test /nodynamiccopyright/
 * @bug 6911256 6964740
 * @author Joseph D. Darcy
 * @summary Strange TWRs
 * @compile WeirdTwr.java
 * @run main WeirdTwr
 */

public class WeirdTwr implements AutoCloseable {
    private static int closeCount = 0;
    @org.junit.jupiter.api.DisplayName("main WeirdTwr")
    @org.junit.jupiter.api.Test
    void regression1() throws Throwable {
        String[] args = {};
        try(WeirdTwr r1 = new WeirdTwr(); WeirdTwr r2 = r1) {
            if (r1 != r2)
                throw new RuntimeException("Unexpected inequality.");
        }
        if (closeCount != 2)
            throw new RuntimeException("bad closeCount" + closeCount);
    }

    public void close() {
        closeCount++;
    }
}
