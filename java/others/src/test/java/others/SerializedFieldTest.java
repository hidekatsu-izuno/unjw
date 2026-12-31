// SPDX-License-Identifier: Apache-2.0
package others;

import com.sun.source.util.JavacTask;
import java.io.*;
import java.net.URI;
import java.util.*;
import javax.lang.model.util.ElementFilter;
import javax.tools.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class SerializedFieldTest {
    @Test void compilerExposesSourceRetentionAnnotationsBeforeClassEmission() throws Exception {
        var source = SimpleJavaFileObject.forSource(URI.create("string:///Entry.java"), """
                import java.io.*;
                @SuppressWarnings({"serial", "unused"})
                class Entry implements Serializable {
                    @Serial private static final long serialVersionUID = 3L;
                    int count;
                }
                """);
        var compiler = ToolProvider.getSystemJavaCompiler();
        try (var files = compiler.getStandardFileManager(null, Locale.ROOT, null)) {
            var task = (JavacTask) compiler.getTask(null, files, null, List.of("-proc:none"), null, List.of(source));
            task.analyze();
            var entry = task.getElements().getTypeElement("Entry");
            assertArrayEquals(new String[]{"serial", "unused"}, entry.getAnnotation(SuppressWarnings.class).value());
            var fields = ElementFilter.fieldsIn(entry.getEnclosedElements());
            var serial = InvocationEvidence.observed(Serial.class, fields.getFirst().getAnnotation(Serial.class));
            assertEquals(Serial.class, serial.annotationType());
            assertEquals(3L, fields.getFirst().getConstantValue());
            assertNull(fields.getLast().getAnnotation(Serial.class));
        }
    }

    @SuppressWarnings("deprecation")
    static class WriteFields extends ObjectOutputStream.PutField {
        final ObjectOutputStream.PutField fields;
        WriteFields(ObjectOutputStream stream) throws IOException { super(); fields = stream.putFields(); }
        public void write(ObjectOutput out) throws IOException { fields.write(out); }
        public void put(String key, byte value) { fields.put(key, value); }
        public void put(String key, boolean value) { fields.put(key, value); }
        public void put(String key, char value) { fields.put(key, value); }
        public void put(String key, short value) { fields.put(key, value); }
        public void put(String key, int value) { fields.put(key, value); }
        public void put(String key, long value) { fields.put(key, value); }
        public void put(String key, float value) { fields.put(key, value); }
        public void put(String key, double value) { fields.put(key, value); }
        public void put(String key, Object value) { fields.put(key, value); }
    }

    static class ReadFields extends ObjectInputStream.GetField {
        final ObjectInputStream.GetField fields;
        ReadFields(ObjectInputStream stream) throws IOException, ClassNotFoundException {
            super();
            fields = stream.readFields();
        }
        public ObjectStreamClass getObjectStreamClass() { return fields.getObjectStreamClass(); }
        public boolean defaulted(String key) throws IOException { return fields.defaulted(key); }
        public byte get(String key, byte fallback) throws IOException { return fields.get(key, fallback); }
        public boolean get(String key, boolean fallback) throws IOException { return fields.get(key, fallback); }
        public char get(String key, char fallback) throws IOException { return fields.get(key, fallback); }
        public short get(String key, short fallback) throws IOException { return fields.get(key, fallback); }
        public int get(String key, int fallback) throws IOException { return fields.get(key, fallback); }
        public long get(String key, long fallback) throws IOException { return fields.get(key, fallback); }
        public float get(String key, float fallback) throws IOException { return fields.get(key, fallback); }
        public double get(String key, double fallback) throws IOException { return fields.get(key, fallback); }
        public Object get(String key, Object fallback) throws IOException, ClassNotFoundException { return fields.get(key, fallback); }
    }

    static class Entry implements Serializable {
        @Serial private static final long serialVersionUID = 3L;
        int count;
        String label;
        transient int encoded;

        @Serial private void writeObject(ObjectOutputStream out) throws IOException {
            var fields = new WriteFields(out);
            fields.put("count", count + 1);
            fields.put("label", label);
            assertThrows(IllegalArgumentException.class, () -> fields.put("count", false));
            out.writeFields();
        }

        @Serial private void readObject(ObjectInputStream in) throws IOException, ClassNotFoundException {
            var fields = new ReadFields(in);
            assertEquals(3L, fields.getObjectStreamClass().getSerialVersionUID());
            assertFalse(fields.defaulted("label"));
            assertThrows(IllegalArgumentException.class, () -> fields.get("missing", 0));
            encoded = fields.get("count", -1);
            count = encoded - 1;
            label = (String) fields.get("label", "absent");
        }
    }

    @Test void storedFieldValueIsDecodedAndExplicitNullDoesNotUseTheFallback() throws Exception {
        var entry = new Entry();
        entry.count = 6;
        var bytes = new ByteArrayOutputStream();
        try (var out = new ObjectOutputStream(bytes)) { out.writeObject(entry); }
        try (var in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
            Serializable value = InvocationEvidence.observed(Serializable.class, in.readObject());
            var copy = assertInstanceOf(Entry.class, value);
            assertNotSame(entry, copy);
            assertEquals(7, copy.encoded);
            assertEquals(entry.count, copy.count);
            assertNull(copy.label);
        }
    }
}
