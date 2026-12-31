// SPDX-License-Identifier: Apache-2.0

package others;

import org.junit.jupiter.api.Test;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;

import static org.junit.jupiter.api.Assertions.*;

class CompletionStageChainTest {
    @Test
    void thenApplyAsync15386() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        assertEquals(14, stage.thenApplyAsync(v -> v * 2).toCompletableFuture().get(10, TimeUnit.SECONDS).intValue());
    }

    @Test
    void thenAcceptAsync15389() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        AtomicInteger observed = new AtomicInteger();
        assertNull(stage.thenAcceptAsync(v -> observed.set(v)).toCompletableFuture().get(10, TimeUnit.SECONDS));
        assertEquals(7, observed.get());
    }

    @Test
    void thenAcceptAsync15390() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        AtomicInteger observed = new AtomicInteger();
        assertNull(stage.thenAcceptAsync(v -> observed.set(v), Runnable::run).toCompletableFuture().get(10, TimeUnit.SECONDS));
        assertEquals(7, observed.get());
    }

    @Test
    void thenRun15391() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        AtomicInteger observed = new AtomicInteger();
        assertNull(stage.thenRun(() -> observed.set(1)).toCompletableFuture().get(10, TimeUnit.SECONDS));
        assertEquals(1, observed.get());
    }

    @Test
    void thenRunAsync15392() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        AtomicInteger observed = new AtomicInteger();
        assertNull(stage.thenRunAsync(() -> observed.set(1)).toCompletableFuture().get(10, TimeUnit.SECONDS));
        assertEquals(1, observed.get());
    }

    @Test
    void thenRunAsync15393() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        AtomicInteger observed = new AtomicInteger();
        assertNull(stage.thenRunAsync(() -> observed.set(1), Runnable::run).toCompletableFuture().get(10, TimeUnit.SECONDS));
        assertEquals(1, observed.get());
    }

    @Test
    void thenCombineAsync15395() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        assertEquals(12, stage.thenCombineAsync(CompletableFuture.completedFuture(5), (a, b) -> a + b).toCompletableFuture().get(10, TimeUnit.SECONDS).intValue());
    }

    @Test
    void thenCombineAsync15396() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        assertEquals(12, stage.thenCombineAsync(CompletableFuture.completedFuture(5), (a, b) -> a + b, Runnable::run).toCompletableFuture().get(10, TimeUnit.SECONDS).intValue());
    }

    @Test
    void thenAcceptBothAsync15398() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        AtomicInteger observed = new AtomicInteger();
        assertNull(stage.thenAcceptBothAsync(CompletableFuture.completedFuture(5), (a, b) -> observed.set(a + b)).toCompletableFuture().get(10, TimeUnit.SECONDS));
        assertEquals(12, observed.get());
    }

    @Test
    void runAfterBothAsync15401() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        AtomicInteger observed = new AtomicInteger();
        assertNull(stage.runAfterBothAsync(CompletableFuture.completedFuture(5), () -> observed.set(1)).toCompletableFuture().get(10, TimeUnit.SECONDS));
        assertEquals(1, observed.get());
    }

    @Test
    void runAfterBothAsync15402() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        AtomicInteger observed = new AtomicInteger();
        assertNull(stage.runAfterBothAsync(CompletableFuture.completedFuture(5), () -> observed.set(1), Runnable::run).toCompletableFuture().get(10, TimeUnit.SECONDS));
        assertEquals(1, observed.get());
    }

    @Test
    void applyToEitherAsync15404() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        assertEquals(14, stage.applyToEitherAsync(new CompletableFuture<Integer>(), v -> v * 2).toCompletableFuture().get(10, TimeUnit.SECONDS).intValue());
    }

    @Test
    void applyToEitherAsync15405() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        assertEquals(14, stage.applyToEitherAsync(new CompletableFuture<Integer>(), v -> v * 2, Runnable::run).toCompletableFuture().get(10, TimeUnit.SECONDS).intValue());
    }

    @Test
    void acceptEitherAsync15407() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        AtomicInteger observed = new AtomicInteger();
        assertNull(stage.acceptEitherAsync(new CompletableFuture<Integer>(), v -> observed.set(v)).toCompletableFuture().get(10, TimeUnit.SECONDS));
        assertEquals(7, observed.get());
    }

    @Test
    void acceptEitherAsync15408() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        AtomicInteger observed = new AtomicInteger();
        assertNull(stage.acceptEitherAsync(new CompletableFuture<Integer>(), v -> observed.set(v), Runnable::run).toCompletableFuture().get(10, TimeUnit.SECONDS));
        assertEquals(7, observed.get());
    }

    @Test
    void runAfterEitherAsync15410() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        AtomicInteger observed = new AtomicInteger();
        assertNull(stage.runAfterEitherAsync(new CompletableFuture<Integer>(), () -> observed.set(1)).toCompletableFuture().get(10, TimeUnit.SECONDS));
        assertEquals(1, observed.get());
    }

    @Test
    void runAfterEitherAsync15411() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        AtomicInteger observed = new AtomicInteger();
        assertNull(stage.runAfterEitherAsync(new CompletableFuture<Integer>(), () -> observed.set(1), Runnable::run).toCompletableFuture().get(10, TimeUnit.SECONDS));
        assertEquals(1, observed.get());
    }

    @Test
    void thenCompose15412() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        assertEquals(14, stage.thenCompose(v -> CompletableFuture.completedFuture(v * 2)).toCompletableFuture().get(10, TimeUnit.SECONDS).intValue());
    }

    @Test
    void thenComposeAsync15413() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        assertEquals(14, stage.thenComposeAsync(v -> CompletableFuture.completedFuture(v * 2)).toCompletableFuture().get(10, TimeUnit.SECONDS).intValue());
    }

    @Test
    void thenComposeAsync15414() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        assertEquals(14, stage.thenComposeAsync(v -> CompletableFuture.completedFuture(v * 2), Runnable::run).toCompletableFuture().get(10, TimeUnit.SECONDS).intValue());
    }

    @Test
    void handle15415() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        assertEquals(8, stage.handle((v, error) -> error == null ? v + 1 : -1).toCompletableFuture().get(10, TimeUnit.SECONDS).intValue());
    }

    @Test
    void handleAsync15416() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        assertEquals(8, stage.handleAsync((v, error) -> error == null ? v + 1 : -1).toCompletableFuture().get(10, TimeUnit.SECONDS).intValue());
    }

    @Test
    void handleAsync15417() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        assertEquals(8, stage.handleAsync((v, error) -> error == null ? v + 1 : -1, Runnable::run).toCompletableFuture().get(10, TimeUnit.SECONDS).intValue());
    }

    @Test
    void whenCompleteAsync15419() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        AtomicInteger observed = new AtomicInteger();
        assertEquals(7, stage.whenCompleteAsync((v, error) -> observed.set(error == null ? v : -1)).toCompletableFuture().get(10, TimeUnit.SECONDS).intValue());
        assertEquals(7, observed.get());
    }

    @Test
    void whenCompleteAsync15420() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.completedFuture(7);
        AtomicInteger observed = new AtomicInteger();
        assertEquals(7, stage.whenCompleteAsync((v, error) -> observed.set(error == null ? v : -1), Runnable::run).toCompletableFuture().get(10, TimeUnit.SECONDS).intValue());
        assertEquals(7, observed.get());
    }

    @Test
    void exceptionally15421() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.failedFuture(new IllegalStateException("sample"));
        assertEquals(11, stage.exceptionally(err -> 11).toCompletableFuture().get(10, TimeUnit.SECONDS).intValue());
    }

    @Test
    void exceptionallyAsync15423() throws Exception {
        CompletionStage<Integer> stage = CompletableFuture.failedFuture(new IllegalStateException("sample"));
        assertEquals(11, stage.exceptionallyAsync(err -> 11, Runnable::run).toCompletableFuture().get(10, TimeUnit.SECONDS).intValue());
    }
}
