// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class MapTransitionsTest {

    @Test
    void map13776() throws Exception {
        java.util.HashMap map = new java.util.HashMap();
        map.put("key", "old");
        assertEquals(false, map.containsValue("key"));
    }

    @Test
    void map13782() throws Exception {
        java.util.HashMap map = new java.util.HashMap();
        map.put("key", "old");
        assertEquals("true:null:0", String.valueOf(map.remove("key", "old")) + ":" + map.get("key") + ":" + map.size());
    }

    @Test
    void map13784() throws Exception {
        java.util.HashMap map = new java.util.HashMap();
        map.put("key", "old");
        assertEquals("old:old:1", String.valueOf(map.replace("key", "old")) + ":" + map.get("key") + ":" + map.size());
    }

    @Test
    void map13787() throws Exception {
        java.util.HashMap map = new java.util.HashMap();
        map.put("key", "old");
        assertEquals("new:new:1", String.valueOf(map.compute("key", (first, second) -> "new")) + ":" + map.get("key") + ":" + map.size());
    }

    @Test
    void map13790() throws Exception {
        java.util.HashMap map = new java.util.HashMap();
        map.put("key", "old");
        map.replaceAll((first, second) -> "new");
        assertEquals(1, map.size());
    }

    @Test
    void map13819() throws Exception {
        java.util.Hashtable map = new java.util.Hashtable();
        map.put("key", "old");
        assertEquals(false, map.contains("key"));
    }

    @Test
    void map13820() throws Exception {
        java.util.Hashtable map = new java.util.Hashtable();
        map.put("key", "old");
        assertEquals(false, map.containsValue("key"));
    }

    @Test
    void map13826() throws Exception {
        java.util.Hashtable map = new java.util.Hashtable();
        map.put("key", "old");
        map.putAll(Map.of("more", "value"));
        assertEquals(2, map.size());
    }

    @Test
    void map13829() throws Exception {
        java.util.Hashtable map = new java.util.Hashtable();
        map.put("key", "old");
        assertEquals("{key=old}", map.toString());
    }

    @Test
    void map13833() throws Exception {
        java.util.Hashtable map = new java.util.Hashtable();
        map.put("key", "old");
        assertEquals(false, map.equals("key"));
    }

    @Test
    void map13837() throws Exception {
        java.util.Hashtable map = new java.util.Hashtable();
        map.put("key", "old");
        map.replaceAll((first, second) -> "new");
        assertEquals(1, map.size());
    }

    @Test
    void map13838() throws Exception {
        java.util.Hashtable map = new java.util.Hashtable();
        map.put("key", "old");
        assertEquals("old:old:1", String.valueOf(map.putIfAbsent("key", "old")) + ":" + map.get("key") + ":" + map.size());
    }

    @Test
    void map13839() throws Exception {
        java.util.Hashtable map = new java.util.Hashtable();
        map.put("key", "old");
        assertEquals("true:null:0", String.valueOf(map.remove("key", "old")) + ":" + map.get("key") + ":" + map.size());
    }

    @Test
    void map13840() throws Exception {
        java.util.Hashtable map = new java.util.Hashtable();
        map.put("key", "old");
        assertEquals("true:next:1", String.valueOf(map.replace("key", "old", "next")) + ":" + map.get("key") + ":" + map.size());
    }

    @Test
    void map13841() throws Exception {
        java.util.Hashtable map = new java.util.Hashtable();
        map.put("key", "old");
        assertEquals("old:old:1", String.valueOf(map.replace("key", "old")) + ":" + map.get("key") + ":" + map.size());
    }

    @Test
    void map13842() throws Exception {
        java.util.Hashtable map = new java.util.Hashtable();
        map.put("key", "old");
        assertEquals("new:old:2", String.valueOf(map.computeIfAbsent("missing", key -> "new")) + ":" + map.get("key") + ":" + map.size());
    }

    @Test
    void map13843() throws Exception {
        java.util.Hashtable map = new java.util.Hashtable();
        map.put("key", "old");
        assertEquals("new:new:1", String.valueOf(map.computeIfPresent("key", (first, second) -> "new")) + ":" + map.get("key") + ":" + map.size());
    }

    @Test
    void map13844() throws Exception {
        java.util.Hashtable map = new java.util.Hashtable();
        map.put("key", "old");
        assertEquals("new:new:1", String.valueOf(map.compute("key", (first, second) -> "new")) + ":" + map.get("key") + ":" + map.size());
    }

    @Test
    void map13888() throws Exception {
        java.util.IdentityHashMap map = new java.util.IdentityHashMap();
        map.put("key", "old");
        assertEquals(false, map.isEmpty());
    }

    @Test
    void map13891() throws Exception {
        java.util.IdentityHashMap map = new java.util.IdentityHashMap();
        map.put("key", "old");
        assertEquals(false, map.containsValue("key"));
    }

    @Test
    void map13893() throws Exception {
        java.util.IdentityHashMap map = new java.util.IdentityHashMap();
        map.put("key", "old");
        map.putAll(Map.of("more", "value"));
        assertEquals(2, map.size());
    }

    @Test
    void map13894() throws Exception {
        java.util.IdentityHashMap map = new java.util.IdentityHashMap();
        map.put("key", "old");
        assertEquals("old:null:0", String.valueOf(map.remove("key")) + ":" + map.get("key") + ":" + map.size());
    }

    @Test
    void map13903() throws Exception {
        java.util.IdentityHashMap map = new java.util.IdentityHashMap();
        map.put("key", "old");
        map.replaceAll((first, second) -> "new");
        assertEquals(1, map.size());
    }

    @Test
    void map13969() throws Exception {
        java.util.LinkedHashMap map = new java.util.LinkedHashMap();
        map.put("key", "old");
        assertEquals(1, map.sequencedKeySet().size());
    }

    @Test
    void map13971() throws Exception {
        java.util.LinkedHashMap map = new java.util.LinkedHashMap();
        map.put("key", "old");
        assertEquals(1, map.sequencedValues().size());
    }

    @Test
    void map13973() throws Exception {
        java.util.LinkedHashMap map = new java.util.LinkedHashMap();
        map.put("key", "old");
        assertEquals(1, map.sequencedEntrySet().size());
    }

    @Test
    void map14506() throws Exception {
        java.util.Properties map = new java.util.Properties();
        map.put("key", "old");
        map.storeToXML(new java.io.ByteArrayOutputStream(), "sample", java.nio.charset.StandardCharsets.UTF_8);
        assertEquals(1, map.size());
    }

    @Test
    void map14517() throws Exception {
        java.util.Properties map = new java.util.Properties();
        map.put("key", "old");
        assertEquals(false, map.contains("key"));
    }

    @Test
    void map14518() throws Exception {
        java.util.Properties map = new java.util.Properties();
        map.put("key", "old");
        assertEquals(false, map.containsValue("key"));
    }

    @Test
    void map14523() throws Exception {
        java.util.Properties map = new java.util.Properties();
        map.put("key", "old");
        map.putAll(Map.of("more", "value"));
        assertEquals(2, map.size());
    }

    @Test
    void map14524() throws Exception {
        java.util.Properties map = new java.util.Properties();
        map.put("key", "old");
        map.clear();
        assertEquals(0, map.size());
    }

    @Test
    void map14526() throws Exception {
        java.util.Properties map = new java.util.Properties();
        map.put("key", "old");
        assertEquals(1, map.keySet().size());
    }

    @Test
    void map14527() throws Exception {
        java.util.Properties map = new java.util.Properties();
        map.put("key", "old");
        assertEquals(1, map.values().size());
    }

    @Test
    void map14531() throws Exception {
        java.util.Properties map = new java.util.Properties();
        map.put("key", "old");
        assertEquals("old", map.getOrDefault("key", "old"));
    }

    @Test
    void map14533() throws Exception {
        java.util.Properties map = new java.util.Properties();
        map.put("key", "old");
        map.replaceAll((first, second) -> "new");
        assertEquals(1, map.size());
    }

    @Test
    void map14534() throws Exception {
        java.util.Properties map = new java.util.Properties();
        map.put("key", "old");
        assertEquals("old:old:1", String.valueOf(map.putIfAbsent("key", "old")) + ":" + map.get("key") + ":" + map.size());
    }

    @Test
    void map14535() throws Exception {
        java.util.Properties map = new java.util.Properties();
        map.put("key", "old");
        assertEquals("true:null:0", String.valueOf(map.remove("key", "old")) + ":" + map.get("key") + ":" + map.size());
    }

    @Test
    void map14536() throws Exception {
        java.util.Properties map = new java.util.Properties();
        map.put("key", "old");
        assertEquals("true:next:1", String.valueOf(map.replace("key", "old", "next")) + ":" + map.get("key") + ":" + map.size());
    }

    @Test
    void map14537() throws Exception {
        java.util.Properties map = new java.util.Properties();
        map.put("key", "old");
        assertEquals("old:old:1", String.valueOf(map.replace("key", "old")) + ":" + map.get("key") + ":" + map.size());
    }

    @Test
    void map14538() throws Exception {
        java.util.Properties map = new java.util.Properties();
        map.put("key", "old");
        assertEquals("new:old:2", String.valueOf(map.computeIfAbsent("missing", key -> "new")) + ":" + map.get("key") + ":" + map.size());
    }

    @Test
    void map14539() throws Exception {
        java.util.Properties map = new java.util.Properties();
        map.put("key", "old");
        assertEquals("new:new:1", String.valueOf(map.computeIfPresent("key", (first, second) -> "new")) + ":" + map.get("key") + ":" + map.size());
    }

    @Test
    void map14540() throws Exception {
        java.util.Properties map = new java.util.Properties();
        map.put("key", "old");
        assertEquals("new:new:1", String.valueOf(map.compute("key", (first, second) -> "new")) + ":" + map.get("key") + ":" + map.size());
    }

    @Test
    void map14541() throws Exception {
        java.util.Properties map = new java.util.Properties();
        map.put("key", "old");
        assertEquals("new:new:1", String.valueOf(map.merge("key", "old", (first, second) -> "new")) + ":" + map.get("key") + ":" + map.size());
    }

    @Test
    void map15059() throws Exception {
        java.util.TreeMap map = new java.util.TreeMap();
        map.put("key", "old");
        assertEquals(0, map.headMap("key").size());
    }

    @Test
    void map15060() throws Exception {
        java.util.TreeMap map = new java.util.TreeMap();
        map.put("key", "old");
        assertEquals(1, map.tailMap("key").size());
    }

    @Test
    void map15628() throws Exception {
        java.util.concurrent.ConcurrentSkipListMap map = new java.util.concurrent.ConcurrentSkipListMap();
        map.put("key", "old");
        assertThrows(java.lang.UnsupportedOperationException.class, () -> map.putFirst("key", "old"));
    }

    @Test
    void map15629() throws Exception {
        java.util.concurrent.ConcurrentSkipListMap map = new java.util.concurrent.ConcurrentSkipListMap();
        map.put("key", "old");
        assertThrows(java.lang.UnsupportedOperationException.class, () -> map.putLast("key", "old"));
    }

    @Test
    void map15634() throws Exception {
        java.util.concurrent.ConcurrentSkipListMap map = new java.util.concurrent.ConcurrentSkipListMap();
        map.put("key", "old");
        assertEquals(0, map.headMap("key").size());
    }
}
