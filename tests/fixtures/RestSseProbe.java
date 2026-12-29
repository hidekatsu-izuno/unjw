import jakarta.ws.rs.*;
import jakarta.ws.rs.client.*;
import jakarta.ws.rs.core.*;
import jakarta.ws.rs.sse.*;
import java.util.*;
import java.util.concurrent.*;

public class RestSseProbe {
    static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }
    static void run(WebTarget target, String path, int expectedStatus) throws Exception {
        target=target.path(path);
        if (path.equals("large") || path.equals("exact")) target.property("unjw.rest.maxEventBytes", 32);
        CountDownLatch finished=new CountDownLatch(1);
        List<InboundSseEvent> seen=new ArrayList<>();
        List<Throwable> errors=new ArrayList<>();
        int[] completed={0};
        try (SseEventSource source=SseEventSource.target(target).reconnectingEvery(1,TimeUnit.MILLISECONDS).build()) {
            check(!source.isOpen(),"state");
            try {
                source.register(null);
                throw new AssertionError("null listener");
            } catch (IllegalArgumentException expected) {}
            source.register(e -> {
                seen.add(e);
                if (path.equals("close")) source.close();
            }, error -> { errors.add(error); finished.countDown(); },
            () -> { completed[0]++; finished.countDown(); });
            source.open();
            check(finished.await(10,TimeUnit.SECONDS),path+" timeout");
            check(!source.isOpen(),path+" still open");
            check(source.close(1,TimeUnit.SECONDS),path+" worker not finished");
            try {
                source.open();
                throw new AssertionError("reopen");
            } catch (IllegalStateException expected) {}
            if (expectedStatus!=0) {
                check(errors.size()==1 && completed[0]==0,path+" callbacks");
                Throwable e=errors.get(0);
                if (expectedStatus<0) {
                    check(e instanceof ProcessingException,e.toString());
                    check(seen.size()==1 && seen.get(0).readData().length()==26, "valid event before overflow");
                }
                else check(e instanceof WebApplicationException &&
                        ((WebApplicationException)e).getResponse().getStatus()==expectedStatus,e.toString());
            } else {
                if (!errors.isEmpty()) throw new AssertionError(path,errors.get(0));
                check(completed[0]==1,path+" completed");
                if (path.equals("events")) {
                    check(seen.size()==2,"event count");
                    InboundSseEvent first=seen.get(0);
                    check("42".equals(first.getId()) && "msg".equals(first.getName()),"event metadata");
                    check("hello".equals(first.getComment()),"comment");
                    check(first.isReconnectDelaySet() && first.getReconnectDelay()==15,"delay");
                    check(first.readData().equals("東京🚀\ntwo"),"UTF-8");
                    check(first.readData(String.class).equals(first.readData()),"string");
                    check(Arrays.equals(first.readData(byte[].class),first.readData().getBytes("UTF-8")),"bytes");
                    check(seen.get(1).isEmpty() && !seen.get(1).isReconnectDelaySet(),"empty");
                } else if (path.equals("split") || path.equals("exact")) {
                    check(seen.size()==2, path+" event count");
                    check(seen.get(0).readData().length()==(path.equals("split")?32768:25), path+" data");
                    check("after".equals(seen.get(1).readData()), path+" second event");
                } else check(seen.size()==(path.equals("close")?1:0),path+" count");
            }
        }
        System.out.println("PASS SSE "+path);
    }
    static void stopIdle(WebTarget target) throws Exception {
        CountDownLatch received=new CountDownLatch(1);
        List<Throwable> errors=new ArrayList<>();
        try (SseEventSource source=SseEventSource.target(target.path("idle")).build()) {
            source.register(e -> received.countDown(), errors::add);
            source.open();
            check(received.await(5,TimeUnit.SECONDS),"missing initial event");
            Thread.sleep(100);
            check(source.isOpen(),"stream ended before close");
            check(source.close(2,TimeUnit.SECONDS),"worker failed to stop");
            check(!source.isOpen() && errors.isEmpty(),"idle close failed");
        }
        System.out.println("PASS SSE close during idle read");
    }
    public static void main(String[] args) throws Exception {
        try (Client client=ClientBuilder.newClient()) {
            WebTarget target=client.target(args[0]);
            run(target,"events",0);
            run(target,"split",0);
            run(target,"exact",0);
            run(target,"empty",0);
            run(target,"wrong",200);
            run(target,"missing",404);
            run(target,"bad-retry",503);
            run(target,"retry",0);
            run(target,"default-large",-1);
            run(target,"large",-1);
            run(target,"close",0);
            stopIdle(target);
        }
    }
}
