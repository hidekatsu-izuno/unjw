// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.ListResourceBundle;
import java.util.logging.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings("deprecation")
public class LogRecordTest {
    public static class Messages extends ListResourceBundle {
        protected Object[][] getContents() {
            return new Object[][]{{"key", "value {0}"}};
        }
    }

    private final Logger logger = Logger.getAnonymousLogger(Messages.class.getName());
    private final Exception cause = new Exception("reason");
    private LogRecord record;
    private int count;

    LogRecordTest() {
        logger.setUseParentHandlers(false);
        logger.setLevel(Level.ALL);
        logger.addHandler(new Handler() {
            public void publish(LogRecord event) {
                count++;
                record = event;
            }

            public void close() {}
            public void flush() {}
        });
    }

    @Test
    void disabledLevelDoesNotEvaluateMessage() {
        logger.setLevel(Level.INFO);
        logger.finest(() -> fail("disabled supplier"));
        assertEquals(0, count);
    }

    @Test
    void logPublishesRecord44396() {
        logger.log(Level.INFO, "key");
        assertEquals(1, count);
        assertEquals(Level.INFO, record.getLevel());
        assertEquals("key", record.getMessage());
    }

    @Test
    void logPublishesRecord44397() {
        logger.log(Level.INFO, () -> "key");
        assertEquals(1, count);
        assertEquals(Level.INFO, record.getLevel());
        assertEquals("key", record.getMessage());
    }

    @Test
    void logPublishesRecord44399() {
        logger.log(Level.INFO, "key", new Object[]{"item"});
        assertEquals(1, count);
        assertEquals(Level.INFO, record.getLevel());
        assertEquals("key", record.getMessage());
        assertArrayEquals(new Object[]{"item"}, record.getParameters());
    }

    @Test
    void logPublishesRecord44400() {
        logger.log(Level.INFO, "key", cause);
        assertEquals(1, count);
        assertEquals(Level.INFO, record.getLevel());
        assertEquals("key", record.getMessage());
        assertSame(cause, record.getThrown());
    }

    @Test
    void logPublishesRecord44401() {
        logger.log(Level.INFO, cause, () -> "key");
        assertEquals(1, count);
        assertEquals(Level.INFO, record.getLevel());
        assertEquals("key", record.getMessage());
        assertSame(cause, record.getThrown());
    }

    @Test
    void logpPublishesRecord44402() {
        logger.logp(Level.INFO, "Source", "run", "key");
        assertEquals(1, count);
        assertEquals(Level.INFO, record.getLevel());
        assertEquals("key", record.getMessage());
        assertEquals("Source", record.getSourceClassName());
        assertEquals("run", record.getSourceMethodName());
    }

    @Test
    void logpPublishesRecord44403() {
        logger.logp(Level.INFO, "Source", "run", () -> "key");
        assertEquals(1, count);
        assertEquals(Level.INFO, record.getLevel());
        assertEquals("key", record.getMessage());
        assertEquals("Source", record.getSourceClassName());
        assertEquals("run", record.getSourceMethodName());
    }

    @Test
    void logpPublishesRecord44404() {
        logger.logp(Level.INFO, "Source", "run", "key", "item");
        assertEquals(1, count);
        assertEquals(Level.INFO, record.getLevel());
        assertEquals("key", record.getMessage());
        assertEquals("Source", record.getSourceClassName());
        assertEquals("run", record.getSourceMethodName());
        assertArrayEquals(new Object[]{"item"}, record.getParameters());
    }

    @Test
    void logpPublishesRecord44406() {
        logger.logp(Level.INFO, "Source", "run", "key", cause);
        assertEquals(1, count);
        assertEquals(Level.INFO, record.getLevel());
        assertEquals("key", record.getMessage());
        assertEquals("Source", record.getSourceClassName());
        assertEquals("run", record.getSourceMethodName());
        assertSame(cause, record.getThrown());
    }

    @Test
    void logpPublishesRecord44407() {
        logger.logp(Level.INFO, "Source", "run", cause, () -> "key");
        assertEquals(1, count);
        assertEquals(Level.INFO, record.getLevel());
        assertEquals("key", record.getMessage());
        assertEquals("Source", record.getSourceClassName());
        assertEquals("run", record.getSourceMethodName());
        assertSame(cause, record.getThrown());
    }

    @Test
    void logrbPublishesRecord44408() {
        logger.logrb(Level.INFO, "Source", "run", Messages.class.getName(), "key");
        assertEquals(1, count);
        assertEquals(Level.INFO, record.getLevel());
        assertEquals("key", record.getMessage());
        assertEquals("Source", record.getSourceClassName());
        assertEquals("run", record.getSourceMethodName());
        assertEquals("value {0}", record.getResourceBundle().getString(record.getMessage()));
    }

    @Test
    void logrbPublishesRecord44409() {
        logger.logrb(Level.INFO, "Source", "run", Messages.class.getName(), "key", "item");
        assertEquals(1, count);
        assertEquals(Level.INFO, record.getLevel());
        assertEquals("key", record.getMessage());
        assertEquals("Source", record.getSourceClassName());
        assertEquals("run", record.getSourceMethodName());
        assertArrayEquals(new Object[]{"item"}, record.getParameters());
        assertEquals("value {0}", record.getResourceBundle().getString(record.getMessage()));
    }

    @Test
    void logrbPublishesRecord44410() {
        logger.logrb(Level.INFO, "Source", "run", Messages.class.getName(), "key", new Object[]{"item"});
        assertEquals(1, count);
        assertEquals(Level.INFO, record.getLevel());
        assertEquals("key", record.getMessage());
        assertEquals("Source", record.getSourceClassName());
        assertEquals("run", record.getSourceMethodName());
        assertArrayEquals(new Object[]{"item"}, record.getParameters());
        assertEquals("value {0}", record.getResourceBundle().getString(record.getMessage()));
    }

    @Test
    void logrbPublishesRecord44412() {
        logger.logrb(Level.INFO, new Messages(), "key", new Object[]{"item"});
        assertEquals(1, count);
        assertEquals(Level.INFO, record.getLevel());
        assertEquals("key", record.getMessage());
        assertArrayEquals(new Object[]{"item"}, record.getParameters());
        assertEquals("value {0}", record.getResourceBundle().getString(record.getMessage()));
    }

    @Test
    void logrbPublishesRecord44413() {
        logger.logrb(Level.INFO, "Source", "run", Messages.class.getName(), "key", cause);
        assertEquals(1, count);
        assertEquals(Level.INFO, record.getLevel());
        assertEquals("key", record.getMessage());
        assertEquals("Source", record.getSourceClassName());
        assertEquals("run", record.getSourceMethodName());
        assertSame(cause, record.getThrown());
        assertEquals("value {0}", record.getResourceBundle().getString(record.getMessage()));
    }

    @Test
    void logrbPublishesRecord44414() {
        logger.logrb(Level.INFO, "Source", "run", new Messages(), "key", cause);
        assertEquals(1, count);
        assertEquals(Level.INFO, record.getLevel());
        assertEquals("key", record.getMessage());
        assertEquals("Source", record.getSourceClassName());
        assertEquals("run", record.getSourceMethodName());
        assertSame(cause, record.getThrown());
        assertEquals("value {0}", record.getResourceBundle().getString(record.getMessage()));
    }

    @Test
    void logrbPublishesRecord44415() {
        logger.logrb(Level.INFO, new Messages(), "key", cause);
        assertEquals(1, count);
        assertEquals(Level.INFO, record.getLevel());
        assertEquals("key", record.getMessage());
        assertSame(cause, record.getThrown());
        assertEquals("value {0}", record.getResourceBundle().getString(record.getMessage()));
    }

    @Test
    void enteringPublishesRecord44417() {
        logger.entering("Source", "run", "item");
        assertEquals(1, count);
        assertEquals(Level.FINER, record.getLevel());
        assertEquals("ENTRY {0}", record.getMessage());
        assertEquals("Source", record.getSourceClassName());
        assertEquals("run", record.getSourceMethodName());
        assertArrayEquals(new Object[]{"item"}, record.getParameters());
    }

    @Test
    void exitingPublishesRecord44419() {
        logger.exiting("Source", "run");
        assertEquals(1, count);
        assertEquals(Level.FINER, record.getLevel());
        assertEquals("RETURN", record.getMessage());
        assertEquals("Source", record.getSourceClassName());
        assertEquals("run", record.getSourceMethodName());
    }

    @Test
    void configPublishesRecord44425() {
        logger.config("key");
        assertEquals(1, count);
        assertEquals(Level.CONFIG, record.getLevel());
        assertEquals("key", record.getMessage());
    }

    @Test
    void finePublishesRecord44426() {
        logger.fine("key");
        assertEquals(1, count);
        assertEquals(Level.FINE, record.getLevel());
        assertEquals("key", record.getMessage());
    }

    @Test
    void finerPublishesRecord44427() {
        logger.finer("key");
        assertEquals(1, count);
        assertEquals(Level.FINER, record.getLevel());
        assertEquals("key", record.getMessage());
    }

    @Test
    void finestPublishesRecord44428() {
        logger.finest("key");
        assertEquals(1, count);
        assertEquals(Level.FINEST, record.getLevel());
        assertEquals("key", record.getMessage());
    }

    @Test
    void warningPublishesRecord44430() {
        logger.warning(() -> "key");
        assertEquals(1, count);
        assertEquals(Level.WARNING, record.getLevel());
        assertEquals("key", record.getMessage());
    }

    @Test
    void configPublishesRecord44432() {
        logger.config(() -> "key");
        assertEquals(1, count);
        assertEquals(Level.CONFIG, record.getLevel());
        assertEquals("key", record.getMessage());
    }

    @Test
    void finePublishesRecord44433() {
        logger.fine(() -> "key");
        assertEquals(1, count);
        assertEquals(Level.FINE, record.getLevel());
        assertEquals("key", record.getMessage());
    }

    @Test
    void finerPublishesRecord44434() {
        logger.finer(() -> "key");
        assertEquals(1, count);
        assertEquals(Level.FINER, record.getLevel());
        assertEquals("key", record.getMessage());
    }

    @Test
    void finestPublishesRecord44435() {
        logger.finest(() -> "key");
        assertEquals(1, count);
        assertEquals(Level.FINEST, record.getLevel());
        assertEquals("key", record.getMessage());
    }
}
