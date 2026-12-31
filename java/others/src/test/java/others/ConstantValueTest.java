// SPDX-License-Identifier: Apache-2.0

package others;

import java.lang.reflect.Field;
import java.nio.charset.StandardCharsets;
import java.util.HexFormat;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.CsvFileSource;

import static org.junit.jupiter.api.Assertions.*;

class ConstantValueTest {
    @ParameterizedTest(name = "{0}.{1}")
    @CsvFileSource(resources = "constants.tsv", delimiter = '\t')
    void readsValueFromRuntime(String owner, String name, String expected) throws Exception {
        Field field = Class.forName(owner).getField(name);
        // Read constants at runtime to avoid javac inlining the reference value.
        Object actual = field.get(null);
        if (expected.equals("enum")) {
            assertTrue(field.isEnumConstant());
            Enum<?> item = (Enum<?>) actual;
            assertEquals(field.getName(), item.name());
            assertEquals(field.getDeclaringClass(), item.getDeclaringClass());
        } else if (expected.startsWith("text:")) {
            byte[] bytes = HexFormat.of().parseHex(expected.substring(5));
            assertEquals(new String(bytes, StandardCharsets.UTF_8), actual);
        } else if (actual instanceof Character ch) {
            assertEquals(Integer.parseInt(expected), (int) ch);
        } else if (actual instanceof Float f) {
            assertEquals(Integer.parseInt(expected), Float.floatToRawIntBits(f));
        } else if (actual instanceof Double d) {
            assertEquals(Long.parseLong(expected), Double.doubleToRawLongBits(d));
        } else {
            assertEquals(expected, String.valueOf(actual));
        }
    }
}
