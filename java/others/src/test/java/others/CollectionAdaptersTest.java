// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.Flow.*;
import java.util.spi.ToolProvider;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class CollectionAdaptersTest {
    static class Index extends Dictionary<String, Integer> {
        final Map<String, Integer> map = new LinkedHashMap<>();
        Index() { super(); }
        public Enumeration<String> keys() { return Collections.enumeration(map.keySet()); }
        public Enumeration<Integer> elements() { return Collections.enumeration(map.values()); }
        public Integer get(Object key) { return map.get(key); }
        public Integer put(String key, Integer value) { return map.put(key, value); }
        public Integer remove(Object key) { return map.remove(key); }
        public boolean isEmpty() { return map.isEmpty(); }
        public int size() { return map.size(); }
    }

    static class Values extends AbstractCollection<Integer> {
        final Index index;
        Values(Index index) { super(); this.index = index; }
        public Iterator<Integer> iterator() { return index.map.values().iterator(); }
        public int size() { return index.size(); }
    }

    @Test void operationsOnLiveValuesDoNotChangeEarlierEnumerationSnapshots() {
        var index = new Index();
        var values = new Values(index);
        index.put("a", 1);
        index.put("b", 2);
        index.put("c", 1);
        var snapshot = Collections.list(index.elements());
        InvocationEvidence.observed(RandomAccess.class, snapshot.subList(0, 2));
        assertTrue(values.removeAll(Set.of(1)));
        assertEquals(List.of("b"), Collections.list(index.keys()));
        assertEquals(2, snapshot.get(1));
        assertArrayEquals(new Integer[]{2}, values.toArray(Integer[]::new));
        values.clear();
        assertTrue(index.isEmpty());
        assertEquals(List.of(1, 2, 1), snapshot);
    }

    @Test void loaderIdentifiesTheRequestedServiceEvenAfterProviderDiscovery() {
        var tools = ServiceLoader.load(ToolProvider.class);
        var description = tools.toString();
        assertTrue(description.contains(ToolProvider.class.getName()));
        assertTrue(tools.stream().anyMatch(provider -> provider.get().name().equals("jar")));
        assertEquals(description, tools.toString());
    }

    static class Lengths extends SubmissionPublisher<Integer> implements Processor<String, Integer> {
        Lengths() { super(Runnable::run, 8); }
        public void onSubscribe(Subscription input) { input.request(Long.MAX_VALUE); }
        public void onNext(String text) { submit(text.length()); }
        public void onError(Throwable error) { closeExceptionally(error); }
        public void onComplete() { close(); }
    }

    @Test void processorDeliversTransformedItemsBeforeCompletion() {
        try (var source = new SubmissionPublisher<String>(Runnable::run, 8); var lengths = new Lengths()) {
            var output = new ArrayList<Integer>();
            var completion = lengths.consume(output::add);
            source.subscribe(lengths);
            assertSame(lengths, InvocationEvidence.observed(Processor.class, source.getSubscribers().getFirst()));
            source.submit("abc");
            source.submit("");
            assertFalse(completion.isDone());
            source.close();
            assertTrue(completion.isDone());
            completion.join();
            assertEquals(List.of(3, 0), output);
        }
    }
}
