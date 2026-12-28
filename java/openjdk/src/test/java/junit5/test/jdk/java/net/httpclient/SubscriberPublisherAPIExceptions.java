/*
 * Copyright (c) 2017, 2018, Oracle and/or its affiliates. All rights reserved.
 * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.
 *
 * This code is free software; you can redistribute it and/or modify it
 * under the terms of the GNU General Public License version 2 only, as
 * published by the Free Software Foundation.
 *
 * This code is distributed in the hope that it will be useful, but WITHOUT
 * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or
 * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License
 * version 2 for more details (a copy is included in the LICENSE file that
 * accompanied this code).
 *
 * You should have received a copy of the GNU General Public License version
 * 2 along with this work; if not, write to the Free Software Foundation,
 * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.
 *
 * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA
 * or visit www.oracle.com if you need additional information or have any
 * questions.
 */

import org.junit.jupiter.api.Assertions;
import java.io.FileNotFoundException;
import java.nio.ByteBuffer;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.nio.file.OpenOption;
import java.util.List;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.Flow;
import java.net.http.HttpHeaders;
import java.net.http.HttpRequest.BodyPublishers;
import java.net.http.HttpResponse.BodyHandler;
import java.net.http.HttpResponse.ResponseInfo;
import java.net.http.HttpResponse.BodyHandlers;
import java.net.http.HttpResponse.BodySubscriber;
import java.net.http.HttpResponse.BodySubscribers;
import java.util.function.Function;


import static java.nio.charset.StandardCharsets.UTF_8;
import static java.nio.file.StandardOpenOption.CREATE;
import static java.nio.file.StandardOpenOption.DELETE_ON_CLOSE;
import static java.nio.file.StandardOpenOption.WRITE;
import static java.nio.file.StandardOpenOption.READ;

/*
 * @test
 * @summary Basic tests for API specified exceptions from Publisher, Handler,
 *          and Subscriber convenience static factory methods.
 * @run testng SubscriberPublisherAPIExceptions
 */

@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)
public class SubscriberPublisherAPIExceptions {

    static final Class<NullPointerException> NPE = NullPointerException.class;
    static final Class<IllegalArgumentException> IAE = IllegalArgumentException.class;
    static final Class<IndexOutOfBoundsException> IOB = IndexOutOfBoundsException.class;

    @org.junit.jupiter.api.Test
    public void publisherAPIExceptions() {
        Assertions.assertThrows(NPE, () -> BodyPublishers.ofByteArray(null));
        Assertions.assertThrows(NPE, () -> BodyPublishers.ofByteArray(null, 0, 1));
        Assertions.assertThrows(IOB, () -> BodyPublishers.ofByteArray(new byte[100],    0, 101));
        Assertions.assertThrows(IOB, () -> BodyPublishers.ofByteArray(new byte[100],    1, 100));
        Assertions.assertThrows(IOB, () -> BodyPublishers.ofByteArray(new byte[100],   -1,  10));
        Assertions.assertThrows(IOB, () -> BodyPublishers.ofByteArray(new byte[100],   99,   2));
        Assertions.assertThrows(IOB, () -> BodyPublishers.ofByteArray(new byte[1],   -100,   1));
        Assertions.assertThrows(NPE, () -> BodyPublishers.ofByteArray(null));
        Assertions.assertThrows(NPE, () -> BodyPublishers.ofFile(null));
        Assertions.assertThrows(NPE, () -> BodyPublishers.ofInputStream(null));
        Assertions.assertThrows(NPE, () -> BodyPublishers.ofString(null));
        Assertions.assertThrows(NPE, () -> BodyPublishers.ofString("A", null));
        Assertions.assertThrows(NPE, () -> BodyPublishers.ofString(null, UTF_8));
        Assertions.assertThrows(NPE, () -> BodyPublishers.ofString(null, null));
    }

    
    public Object[][] nonExistentFiles() {
        List<Path> paths = List.of(Paths.get("doesNotExist"),
                                   Paths.get("tsixEtoNseod"),
                                   Paths.get("doesNotExist2"));
        paths.forEach(p -> {
            if (Files.exists(p))
                throw new AssertionError("Unexpected " + p);
        });

        return paths.stream().map(p -> new Object[] { p }).toArray(Object[][]::new);
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("nonExistentFiles")
    public void fromFileCheck(Path path) throws Exception {
        Assertions.assertThrows(FileNotFoundException.class, () -> {
            BodyPublishers.ofFile(path);
        });
    }

    @org.junit.jupiter.api.Test
    public void handlerAPIExceptions() throws Exception {
        Path path = Paths.get(".").resolve("tt");
        Path file = Files.createFile(Paths.get(".").resolve("aFile"));
        Path doesNotExist = Paths.get(".").resolve("doneNotExist");
        if (Files.exists(doesNotExist))
            throw new AssertionError("Unexpected " + doesNotExist);

        Assertions.assertThrows(NPE, () -> BodyHandlers.ofByteArrayConsumer(null));
        Assertions.assertThrows(NPE, () -> BodyHandlers.ofFile(null));
        Assertions.assertThrows(NPE, () -> BodyHandlers.ofFile(null, CREATE, WRITE));
        Assertions.assertThrows(NPE, () -> BodyHandlers.ofFile(path, (OpenOption[])null));
        Assertions.assertThrows(NPE, () -> BodyHandlers.ofFile(path, new OpenOption[] {null}));
        Assertions.assertThrows(NPE, () -> BodyHandlers.ofFile(path, new OpenOption[] {CREATE, null}));
        Assertions.assertThrows(NPE, () -> BodyHandlers.ofFile(path, new OpenOption[] {null, CREATE}));
        Assertions.assertThrows(NPE, () -> BodyHandlers.ofFile(null, (OpenOption[])null));
        Assertions.assertThrows(NPE, () -> BodyHandlers.ofFileDownload(null, CREATE, WRITE));
        Assertions.assertThrows(NPE, () -> BodyHandlers.ofFileDownload(path, (OpenOption[])null));
        Assertions.assertThrows(NPE, () -> BodyHandlers.ofFileDownload(path, new OpenOption[] {null}));
        Assertions.assertThrows(NPE, () -> BodyHandlers.ofFileDownload(path, new OpenOption[] {CREATE, null}));
        Assertions.assertThrows(NPE, () -> BodyHandlers.ofFileDownload(path, new OpenOption[] {null, CREATE}));
        Assertions.assertThrows(NPE, () -> BodyHandlers.ofFileDownload(null, (OpenOption[])null));
        Assertions.assertThrows(IAE, () -> BodyHandlers.ofFileDownload(file, CREATE, WRITE));
        Assertions.assertThrows(IAE, () -> BodyHandlers.ofFileDownload(doesNotExist, CREATE, WRITE));
        Assertions.assertThrows(NPE, () -> BodyHandlers.ofString(null));
        Assertions.assertThrows(NPE, () -> BodyHandlers.buffering(null, 1));
        Assertions.assertThrows(IAE, () -> BodyHandlers.buffering(new NoOpHandler(), 0));
        Assertions.assertThrows(IAE, () -> BodyHandlers.buffering(new NoOpHandler(), -1));
        Assertions.assertThrows(IAE, () -> BodyHandlers.buffering(new NoOpHandler(), Integer.MIN_VALUE));

        // implementation specific exceptions
        Assertions.assertThrows(IAE, () -> BodyHandlers.ofFile(path, READ));
        Assertions.assertThrows(IAE, () -> BodyHandlers.ofFile(path, DELETE_ON_CLOSE));
        Assertions.assertThrows(IAE, () -> BodyHandlers.ofFile(path, READ, DELETE_ON_CLOSE));
        Assertions.assertThrows(IAE, () -> BodyHandlers.ofFileDownload(path, DELETE_ON_CLOSE));
    }

    @org.junit.jupiter.api.Test
    public void subscriberAPIExceptions() {
        Path path = Paths.get(".").resolve("tt");
        Assertions.assertThrows(NPE, () -> BodySubscribers.ofByteArrayConsumer(null));
        Assertions.assertThrows(NPE, () -> BodySubscribers.ofFile(null));
        Assertions.assertThrows(NPE, () -> BodySubscribers.ofFile(null, CREATE, WRITE));
        Assertions.assertThrows(NPE, () -> BodySubscribers.ofFile(path, (OpenOption[])null));
        Assertions.assertThrows(NPE, () -> BodySubscribers.ofFile(path, new OpenOption[] {null}));
        Assertions.assertThrows(NPE, () -> BodySubscribers.ofFile(path, new OpenOption[] {CREATE, null}));
        Assertions.assertThrows(NPE, () -> BodySubscribers.ofFile(path, new OpenOption[] {null, CREATE}));
        Assertions.assertThrows(NPE, () -> BodySubscribers.ofFile(null, (OpenOption[])null));
        Assertions.assertThrows(NPE, () -> BodySubscribers.ofString(null));
        Assertions.assertThrows(NPE, () -> BodySubscribers.buffering(null, 1));
        Assertions.assertThrows(IAE, () -> BodySubscribers.buffering(new NoOpSubscriber(), 0));
        Assertions.assertThrows(IAE, () -> BodySubscribers.buffering(new NoOpSubscriber(), -1));
        Assertions.assertThrows(IAE, () -> BodySubscribers.buffering(new NoOpSubscriber(), Integer.MIN_VALUE));
        Assertions.assertThrows(NPE, () -> BodySubscribers.mapping(null, Function.identity()));
        Assertions.assertThrows(NPE, () -> BodySubscribers.mapping(BodySubscribers.ofByteArray(), null));
        Assertions.assertThrows(NPE, () -> BodySubscribers.mapping(null, null));

        // implementation specific exceptions
        Assertions.assertThrows(IAE, () -> BodySubscribers.ofFile(path, READ));
        Assertions.assertThrows(IAE, () -> BodySubscribers.ofFile(path, DELETE_ON_CLOSE));
        Assertions.assertThrows(IAE, () -> BodySubscribers.ofFile(path, READ, DELETE_ON_CLOSE));
    }

    static class NoOpHandler implements BodyHandler<Void> {
        @Override public BodySubscriber<Void> apply(ResponseInfo rinfo) { return null; }
    }

    static class NoOpSubscriber implements BodySubscriber<Void> {
        @Override public void onSubscribe(Flow.Subscription subscription) { }
        @Override public void onNext(List<ByteBuffer> item) { }
        @Override public void onError(Throwable throwable) { }
        @Override public void onComplete() { }
        @Override public CompletableFuture<Void> getBody() { return null; }
    }
}
