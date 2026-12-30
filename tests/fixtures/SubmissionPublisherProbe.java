import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.Executor;
import java.util.concurrent.Flow;
import java.util.concurrent.SubmissionPublisher;
import java.util.concurrent.TimeUnit;

public class SubmissionPublisherProbe {
    static final class Sink implements Flow.Subscriber<String> {
        Flow.Subscription token;
        final List<String> events = new ArrayList<>();
        public void onSubscribe(Flow.Subscription sub) {
            token = sub;
            events.add("subscribe");
        }
        public void onNext(String item) { events.add(item); }
        public void onComplete() { events.add("complete"); }
        public void onError(Throwable t) { events.add(t.getClass().getSimpleName()); }
    }

    public static void main(String[] args) {
        Executor direct = Runnable::run;
        SubmissionPublisher<String> p = new SubmissionPublisher<>(direct, 2);
        System.out.println(p.submit("empty") + ":" + p.offer("empty", null));
        Sink sink = new Sink();
        p.subscribe(sink);
        System.out.println(p.getNumberOfSubscribers() + ":" + p.isSubscribed(sink)
                + ":" + (p.getSubscribers().get(0) == sink) + ":" + (p.getExecutor() == direct));
        System.out.println(p.submit("one") + ":" + p.submit("two"));
        System.out.println(p.estimateMaximumLag() + ":" + p.estimateMinimumDemand());
        System.out.println(p.offer("drop", (sub, item) -> {
            System.out.println("full " + (sub == sink) + ":" + item);
            return false;
        }));
        sink.token.request(1);
        System.out.println(sink.events);
        p.close();
        System.out.println(p.isClosed() + ":" + p.hasSubscribers() + ":" + sink.events);
        sink.token.request(1);
        System.out.println(sink.events);
        Sink late = new Sink();
        p.subscribe(late);
        System.out.println(late.events);
        try {
            p.submit("closed");
            throw new AssertionError();
        } catch (IllegalStateException expected) {
            System.out.println("closed");
        }

        SubmissionPublisher<String> q = new SubmissionPublisher<>(direct, 3);
        Sink bad = new Sink(), cancelled = new Sink(), active = new Sink();
        q.subscribe(bad);
        q.subscribe(cancelled);
        q.subscribe(active);
        bad.token.request(0);
        cancelled.token.cancel();
        System.out.println(q.getMaxBufferCapacity() + ":" + q.getNumberOfSubscribers());
        q.offer("pending", 0, TimeUnit.NANOSECONDS, null);
        IllegalStateException cause = new IllegalStateException();
        q.closeExceptionally(cause);
        System.out.println((q.getClosedException() == cause) + ":" + bad.events
                + ":" + cancelled.events + ":" + active.events);

        ArrayDeque<Runnable> work = new ArrayDeque<>();
        SubmissionPublisher<String> queued = new SubmissionPublisher<>(work::add, 8);
        Sink delayed = new Sink();
        queued.subscribe(delayed);
        queued.submit("queued");
        System.out.println(delayed.events);
        while (!work.isEmpty()) work.remove().run();
        delayed.token.request(2);
        queued.close();
        while (!work.isEmpty()) work.remove().run();
        System.out.println(delayed.events);

        SubmissionPublisher<String> values = new SubmissionPublisher<>(direct, 4);
        List<String> received = new ArrayList<>();
        CompletableFuture<Void> done = values.consume(received::add);
        values.submit("a");
        values.submit("b");
        values.close();
        System.out.println(received + ":" + done.isDone() + ":" + done.isCompletedExceptionally());
    }
}
