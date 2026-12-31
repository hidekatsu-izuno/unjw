// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.nio.file.*;
import java.sql.*;
import java.util.*;
import java.util.concurrent.TimeUnit;
import java.util.logging.*;
import javax.naming.*;
import javax.sql.*;
import javax.sql.rowset.*;
import javax.sql.rowset.spi.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

public class RowSetProviderLifecycleTest {
    public static class ReadOnly extends SyncProvider {
        public ReadOnly() { super(); }
        public String getProviderID() { return getClass().getName(); }
        public int getProviderGrade() { return GRADE_NONE; }
        public int getDataSourceLock() { return DATASOURCE_NO_LOCK; }
        public void setDataSourceLock(int mode) throws SyncProviderException {
            if (mode != DATASOURCE_NO_LOCK) throw new SyncProviderException("read only");
        }
        public int supportsUpdatableView() { return NONUPDATABLE_VIEW_SYNC; }
        public String getVersion() { return "1"; }
        public String getVendor() { return "demo"; }
        public RowSetReader getRowSetReader() { return null; }
        public RowSetWriter getRowSetWriter() { return null; }
    }

    static class Directory extends InitialContext {
        final ReadOnly service = new ReadOnly();
        Directory() throws NamingException { super(true); }
        public Object lookup(String name) throws NamingException {
            if (name.equals("demo")) return service;
            throw new NameNotFoundException(name);
        }
        public NamingEnumeration<Binding> listBindings(String name) {
            var entries = List.of(new Binding("demo", service)).iterator();
            return new NamingEnumeration<>() {
                public boolean hasMore() { return entries.hasNext(); }
                public Binding next() { return entries.next(); }
                public void close() {}
                public boolean hasMoreElements() { return hasMore(); }
                public Binding nextElement() { return next(); }
            };
        }
    }

    // SyncFactory has no reset for its context or logger. Use a fresh VM for these changes.
    public static class Probe extends RowSetProvider {
        Probe() { super(); }

        public static void main(String[] args) throws Exception {
            var first = Logger.getAnonymousLogger();
            SyncFactory.setLogger(first);
            System.out.println("first=" + (SyncFactory.getLogger() == first));
            var second = Logger.getAnonymousLogger();
            SyncFactory.setLogger(second, Level.WARNING);
            System.out.println("second=" + (SyncFactory.getLogger() == second) + "/" + second.getLevel());
            SyncFactory.setJNDIContext(new Directory());
            var service = SyncFactory.getInstance(ReadOnly.class.getName());
            System.out.println("provider=" + service.getVendor() + "/" + service.getVersion());
            new Probe().roundTrip();
        }

        private void roundTrip() throws Exception {
            var factory = newFactory();
            var xml = new StringWriter();
            XmlWriter writer = (XmlWriter) Class.forName("com.sun.rowset.internal.WebRowSetXmlWriter")
                    .getConstructor().newInstance();
            XmlReader reader = (XmlReader) Class.forName("com.sun.rowset.internal.WebRowSetXmlReader")
                    .getConstructor().newInstance();
            try (var source = factory.createWebRowSet(); var copy = factory.createWebRowSet()) {
                var meta = new RowSetMetaDataImpl();
                meta.setColumnCount(1);
                meta.setColumnType(1, Types.VARCHAR);
                meta.setColumnName(1, "label");
                meta.setColumnLabel(1, "label");
                source.setMetaData(meta);
                source.moveToInsertRow();
                source.updateString(1, "A<&B");
                source.insertRow();
                source.moveToCurrentRow();
                writer.writeXML(source, xml);
                System.out.println("escaped=" + xml.toString().contains("A&lt;&amp;B"));
                reader.readXML(copy, new StringReader(xml.toString()));
                copy.beforeFirst();
                if (copy.next()) System.out.println("row=" + copy.getString(1) + "/" + copy.rowInserted());
                System.out.println("end=" + !copy.next());
            }
        }
    }

    @Test void providerDiscoveryLoggerReplacementAndXmlRoundTrip(@TempDir Path directory) throws Exception {
        var classes = Path.of(Probe.class.getProtectionDomain().getCodeSource().getLocation().toURI());
        var log = directory.resolve("output");
        var java = Path.of(System.getProperty("java.home"), "bin", File.separatorChar == '/' ? "java" : "java.exe");
        var process = new ProcessBuilder(java.toString(),
                "--add-exports=java.sql.rowset/com.sun.rowset.internal=ALL-UNNAMED",
                "-cp", classes.toString(), Probe.class.getName())
                .redirectErrorStream(true).redirectOutput(log.toFile()).start();
        try {
            assertTrue(process.waitFor(15, TimeUnit.SECONDS));
            var output = Files.readAllLines(log);
            assertEquals(0, process.exitValue(), output.toString());
            assertTrue(output.containsAll(List.of("first=true", "second=true/WARNING", "provider=demo/1",
                    "escaped=true", "row=A<&B/true", "end=true")), output.toString());
        } finally {
            process.destroyForcibly();
        }
    }
}
