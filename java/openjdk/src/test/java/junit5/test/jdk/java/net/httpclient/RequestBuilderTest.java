/*
 * Copyright (c) 2017, 2021, Oracle and/or its affiliates. All rights reserved.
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

/*
 * @test
 * @bug 8276559
 * @summary HttpRequest[.Builder] API and behaviour checks
 * @run testng RequestBuilderTest
 */

import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.net.URI;
import java.net.URISyntaxException;
import java.util.List;
import java.util.Map;
import java.util.Set;

import java.net.http.HttpRequest;
import java.net.http.HttpRequest.BodyPublishers;
import static java.time.Duration.ofNanos;
import static java.time.Duration.ofMinutes;
import static java.time.Duration.ofSeconds;
import static java.time.Duration.ZERO;
import static java.net.http.HttpClient.Version.HTTP_1_1;
import static java.net.http.HttpClient.Version.HTTP_2;
import static java.net.http.HttpRequest.newBuilder;



public class RequestBuilderTest {

    static final URI uri = URI.create("http://foo.com/");
    static final Class<NullPointerException> NPE = NullPointerException.class;
    static final Class<IllegalArgumentException> IAE = IllegalArgumentException.class;
    static final Class<IllegalStateException> ISE = IllegalStateException.class;
    static final Class<NumberFormatException> NFE = NumberFormatException.class;
    static final Class<UnsupportedOperationException> UOE = UnsupportedOperationException.class;

    @org.junit.jupiter.api.Test
    public void testDefaults() {
        List<HttpRequest.Builder> builders = List.of(newBuilder().uri(uri),
                                                     newBuilder(uri),
                                                     newBuilder().copy().uri(uri),
                                                     newBuilder(uri).copy());
        for (HttpRequest.Builder builder : builders) {
            Assertions.assertFalse(builder.build().expectContinue());
            ValueAssertions.assertValueEquals(builder.build().method(), "GET");
            Assertions.assertFalse(builder.build().bodyPublisher().isPresent());
            Assertions.assertFalse(builder.build().version().isPresent());
            Assertions.assertFalse(builder.build().timeout().isPresent());
            Assertions.assertTrue(builder.build().headers() != null);
            ValueAssertions.assertValueEquals(builder.build().headers().map().size(), 0);
        }
    }

    @org.junit.jupiter.api.Test
    public void testNull() {
        HttpRequest.Builder builder = newBuilder();

        Assertions.assertThrows(NPE, () -> newBuilder(null).build());
        Assertions.assertThrows(NPE, () -> newBuilder(uri).uri(null).build());
        Assertions.assertThrows(NPE, () -> builder.uri(null));
        Assertions.assertThrows(NPE, () -> builder.version(null));
        Assertions.assertThrows(NPE, () -> builder.header(null, null));
        Assertions.assertThrows(NPE, () -> builder.header("name", null));
        Assertions.assertThrows(NPE, () -> builder.header(null, "value"));
        Assertions.assertThrows(NPE, () -> builder.headers(null));
        Assertions.assertThrows(NPE, () -> builder.headers(new String[] { null, null }));
        Assertions.assertThrows(NPE, () -> builder.headers(new String[] { "name", null }));
        Assertions.assertThrows(NPE, () -> builder.headers(new String[] { null, "value" }));
        Assertions.assertThrows(NPE, () -> builder.method(null, null));
        Assertions.assertThrows(NPE, () -> builder.method("GET", null));
        Assertions.assertThrows(NPE, () -> builder.method("POST", null));
        Assertions.assertThrows(NPE, () -> builder.method("PUT", null));
        Assertions.assertThrows(NPE, () -> builder.method("DELETE", null));
        Assertions.assertThrows(NPE, () -> builder.setHeader(null, null));
        Assertions.assertThrows(NPE, () -> builder.setHeader("name", null));
        Assertions.assertThrows(NPE, () -> builder.setHeader(null, "value"));
        Assertions.assertThrows(NPE, () -> builder.timeout(null));
        Assertions.assertThrows(NPE, () -> builder.POST(null));
        Assertions.assertThrows(NPE, () -> builder.PUT(null));
    }

    @org.junit.jupiter.api.Test
    public void testURI() {
        Assertions.assertThrows(ISE, () -> newBuilder().build());
        List<URI> uris = List.of(
                URI.create("ws://foo.com"),
                URI.create("wss://foo.com"),
                URI.create("ftp://foo.com"),
                URI.create("mailto:a@b.com"),
                URI.create("scheme:example.com"),
                URI.create("scheme:example.com"),
                URI.create("scheme:example.com/path"),
                URI.create("path"),
                URI.create("/path")
        );
        for (URI u : uris) {
            Assertions.assertThrows(IAE, () -> newBuilder(u));
            Assertions.assertThrows(IAE, () -> newBuilder().uri(u));
        }

        ValueAssertions.assertValueEquals(newBuilder(uri).build().uri(), uri);
        ValueAssertions.assertValueEquals(newBuilder().uri(uri).build().uri(), uri);
        URI https = URI.create("https://foo.com");
        ValueAssertions.assertValueEquals(newBuilder(https).build().uri(), https);
        ValueAssertions.assertValueEquals(newBuilder().uri(https).build().uri(), https);
    }

    @org.junit.jupiter.api.Test
    public void testMethod() {
        HttpRequest request = newBuilder(uri).build();
        ValueAssertions.assertValueEquals(request.method(), "GET");
        Assertions.assertTrue(!request.bodyPublisher().isPresent());

        request = newBuilder(uri).GET().build();
        ValueAssertions.assertValueEquals(request.method(), "GET");
        Assertions.assertTrue(!request.bodyPublisher().isPresent());

        request = newBuilder(uri).POST(BodyPublishers.ofString("")).GET().build();
        ValueAssertions.assertValueEquals(request.method(), "GET");
        Assertions.assertTrue(!request.bodyPublisher().isPresent());

        request = newBuilder(uri).PUT(BodyPublishers.ofString("")).GET().build();
        ValueAssertions.assertValueEquals(request.method(), "GET");
        Assertions.assertTrue(!request.bodyPublisher().isPresent());

        request = newBuilder(uri).DELETE().GET().build();
        ValueAssertions.assertValueEquals(request.method(), "GET");
        Assertions.assertTrue(!request.bodyPublisher().isPresent());

        request = newBuilder(uri).POST(BodyPublishers.ofString("")).build();
        ValueAssertions.assertValueEquals(request.method(), "POST");
        Assertions.assertTrue(request.bodyPublisher().isPresent());

        request = newBuilder(uri).PUT(BodyPublishers.ofString("")).build();
        ValueAssertions.assertValueEquals(request.method(), "PUT");
        Assertions.assertTrue(request.bodyPublisher().isPresent());

        request = newBuilder(uri).DELETE().build();
        ValueAssertions.assertValueEquals(request.method(), "DELETE");
        Assertions.assertTrue(!request.bodyPublisher().isPresent());

        request = newBuilder(uri).HEAD().build();
        ValueAssertions.assertValueEquals(request.method(), "HEAD");
        Assertions.assertFalse(request.bodyPublisher().isPresent());

        request = newBuilder(uri).GET().POST(BodyPublishers.ofString("")).build();
        ValueAssertions.assertValueEquals(request.method(), "POST");
        Assertions.assertTrue(request.bodyPublisher().isPresent());

        request = newBuilder(uri).GET().PUT(BodyPublishers.ofString("")).build();
        ValueAssertions.assertValueEquals(request.method(), "PUT");
        Assertions.assertTrue(request.bodyPublisher().isPresent());

        request = newBuilder(uri).GET().DELETE().build();
        ValueAssertions.assertValueEquals(request.method(), "DELETE");
        Assertions.assertTrue(!request.bodyPublisher().isPresent());

        // CONNECT is disallowed in the implementation, since it is used for
        // tunneling, and is handled separately for security checks.
        Assertions.assertThrows(IAE, () -> newBuilder(uri).method("CONNECT", BodyPublishers.noBody()).build());

        request = newBuilder(uri).method("GET", BodyPublishers.noBody()).build();
        ValueAssertions.assertValueEquals(request.method(), "GET");
        Assertions.assertTrue(request.bodyPublisher().isPresent());

        request = newBuilder(uri).method("POST", BodyPublishers.ofString("")).build();
        ValueAssertions.assertValueEquals(request.method(), "POST");
        Assertions.assertTrue(request.bodyPublisher().isPresent());
    }

    @org.junit.jupiter.api.Test
    public void testHeaders() {
        HttpRequest.Builder builder = newBuilder(uri);

        String[] empty = new String[0];
        Assertions.assertThrows(IAE, () -> builder.headers(empty).build());
        Assertions.assertThrows(IAE, () -> builder.headers("1").build());
        Assertions.assertThrows(IAE, () -> builder.headers("1", "2", "3").build());
        Assertions.assertThrows(IAE, () -> builder.headers("1", "2", "3", "4", "5").build());
        ValueAssertions.assertValueEquals(builder.build().headers().map().size(),0);

        List<HttpRequest> requests = List.of(
                // same header built from different combinations of the API
                newBuilder(uri).header("A", "B").build(),
                newBuilder(uri).headers("A", "B").build(),
                newBuilder(uri).setHeader("A", "B").build(),
                newBuilder(uri).header("A", "F").setHeader("A", "B").build(),
                newBuilder(uri).headers("A", "F").setHeader("A", "B").build()
        );

        for (HttpRequest r : requests) {
            ValueAssertions.assertValueEquals(r.headers().map().size(), 1);
            Assertions.assertTrue(r.headers().firstValue("A").isPresent());
            Assertions.assertTrue(r.headers().firstValue("a").isPresent());
            ValueAssertions.assertValueEquals(r.headers().firstValue("A").get(), "B");
            ValueAssertions.assertValueEquals(r.headers().allValues("A"), List.of("B"));
            ValueAssertions.assertValueEquals(r.headers().allValues("C").size(), 0);
            ValueAssertions.assertValueEquals(r.headers().map().get("A"), List.of("B"));
            Assertions.assertThrows(NFE, () -> r.headers().firstValueAsLong("A"));
            Assertions.assertFalse(r.headers().firstValue("C").isPresent());
            // a non-exhaustive list of mutators
            Assertions.assertThrows(UOE, () -> r.headers().map().put("Z", List.of("Z")));
            Assertions.assertThrows(UOE, () -> r.headers().map().remove("A"));
            Assertions.assertThrows(UOE, () -> r.headers().map().remove("A", "B"));
            Assertions.assertThrows(UOE, () -> r.headers().map().clear());
            Assertions.assertThrows(UOE, () -> r.headers().allValues("A").remove("B"));
            Assertions.assertThrows(UOE, () -> r.headers().allValues("A").remove(1));
            Assertions.assertThrows(UOE, () -> r.headers().allValues("A").clear());
            Assertions.assertThrows(UOE, () -> r.headers().allValues("A").add("Z"));
            Assertions.assertThrows(UOE, () -> r.headers().allValues("A").addAll(List.of("Z")));
            Assertions.assertThrows(UOE, () -> r.headers().allValues("A").add(1, "Z"));
        }

        requests = List.of(
                // same headers built from different combinations of the API
                newBuilder(uri).header("A", "B")
                               .header("C", "D").build(),
                newBuilder(uri).header("A", "B")
                               .headers("C", "D").build(),
                newBuilder(uri).header("A", "B")
                               .setHeader("C", "D").build(),
                newBuilder(uri).headers("A", "B")
                               .headers("C", "D").build(),
                newBuilder(uri).headers("A", "B")
                               .header("C", "D").build(),
                newBuilder(uri).headers("A", "B")
                               .setHeader("C", "D").build(),
                newBuilder(uri).setHeader("A", "B")
                               .setHeader("C", "D").build(),
                newBuilder(uri).setHeader("A", "B")
                               .header("C", "D").build(),
                newBuilder(uri).setHeader("A", "B")
                               .headers("C", "D").build(),
                newBuilder(uri).headers("A", "B", "C", "D").build()
        );

        for (HttpRequest r : requests) {
            ValueAssertions.assertValueEquals(r.headers().map().size(), 2);
            Assertions.assertTrue(r.headers().firstValue("A").isPresent());
            ValueAssertions.assertValueEquals(r.headers().firstValue("A").get(), "B");
            ValueAssertions.assertValueEquals(r.headers().allValues("A"), List.of("B"));
            Assertions.assertTrue(r.headers().firstValue("C").isPresent());
            ValueAssertions.assertValueEquals(r.headers().firstValue("C").get(), "D");
            ValueAssertions.assertValueEquals(r.headers().allValues("C"), List.of("D"));
            ValueAssertions.assertValueEquals(r.headers().map().get("C"), List.of("D"));
            Assertions.assertThrows(NFE, () -> r.headers().firstValueAsLong("C"));
            Assertions.assertFalse(r.headers().firstValue("E").isPresent());
            // a smaller non-exhaustive list of mutators
            Assertions.assertThrows(UOE, () -> r.headers().map().put("Z", List.of("Z")));
            Assertions.assertThrows(UOE, () -> r.headers().map().remove("C"));
            Assertions.assertThrows(UOE, () -> r.headers().allValues("A").remove("B"));
            Assertions.assertThrows(UOE, () -> r.headers().allValues("A").clear());
            Assertions.assertThrows(UOE, () -> r.headers().allValues("C").add("Z"));
        }

        requests = List.of(
                // same multi-value headers built from different combinations of the API
                newBuilder(uri).header("A", "B")
                               .header("A", "C").build(),
                newBuilder(uri).header("A", "B")
                               .headers("A", "C").build(),
                newBuilder(uri).headers("A", "B")
                               .headers("A", "C").build(),
                newBuilder(uri).headers("A", "B")
                               .header("A", "C").build(),
                newBuilder(uri).setHeader("A", "B")
                               .header("A", "C").build(),
                newBuilder(uri).setHeader("A", "B")
                               .headers("A", "C").build(),
                newBuilder(uri).header("A", "D")
                               .setHeader("A", "B")
                               .headers("A", "C").build(),
                newBuilder(uri).headers("A", "B", "A", "C").build()
        );

        for (HttpRequest r : requests) {
            ValueAssertions.assertValueEquals(r.headers().map().size(), 1);
            Assertions.assertTrue(r.headers().firstValue("A").isPresent());
            Assertions.assertTrue(r.headers().allValues("A").containsAll(List.of("B", "C")));
            ValueAssertions.assertValueEquals(r.headers().allValues("C").size(), 0);
            ValueAssertions.assertValueEquals(r.headers().map().get("A"), List.of("B", "C"));
            Assertions.assertThrows(NFE, () -> r.headers().firstValueAsLong("A"));
            Assertions.assertFalse(r.headers().firstValue("C").isPresent());
            // a non-exhaustive list of mutators
            Assertions.assertThrows(UOE, () -> r.headers().map().put("Z", List.of("Z")));
            Assertions.assertThrows(UOE, () -> r.headers().map().remove("A"));
            Assertions.assertThrows(UOE, () -> r.headers().map().remove("A", "B"));
            Assertions.assertThrows(UOE, () -> r.headers().map().clear());
            Assertions.assertThrows(UOE, () -> r.headers().allValues("A").remove("B"));
            Assertions.assertThrows(UOE, () -> r.headers().allValues("A").remove(1));
            Assertions.assertThrows(UOE, () -> r.headers().allValues("A").clear());
            Assertions.assertThrows(UOE, () -> r.headers().allValues("A").add("Z"));
            Assertions.assertThrows(UOE, () -> r.headers().allValues("A").addAll(List.of("Z")));
            Assertions.assertThrows(UOE, () -> r.headers().allValues("A").add(1, "Z"));
        }

        // case-insensitivity
        requests = List.of(
                newBuilder(uri)
                        .header("Accept-Encoding", "gzip, deflate").build(),
                newBuilder(uri)
                        .header("accept-encoding", "gzip, deflate").build(),
                newBuilder(uri)
                        .header("AccePt-EncodINg", "gzip, deflate").build(),
                newBuilder(uri)
                        .header("AcCEpt-EncoDIng", "gzip, deflate").build()
        );
        for (HttpRequest r : requests) {
            for (String name : List.of("Accept-Encoding", "accept-encoding",
                                       "aCCept-EnCODing", "accepT-encodinG")) {
                Assertions.assertTrue(r.headers().firstValue(name).isPresent());
                Assertions.assertTrue(r.headers().allValues(name).contains("gzip, deflate"));
                ValueAssertions.assertValueEquals(r.headers().firstValue(name).get(), "gzip, deflate");
                ValueAssertions.assertValueEquals(r.headers().allValues(name).size(), 1);
                ValueAssertions.assertValueEquals(r.headers().map().size(), 1);
                ValueAssertions.assertValueEquals(r.headers().map().get(name).size(), 1);
                ValueAssertions.assertValueEquals(r.headers().map().get(name).get(0), "gzip, deflate");
            }
        }
    }

    // headers that are allowed now, but weren't before
    private static final Set<String> FORMERLY_RESTRICTED = Set.of("referer", "origin",
            "OriGin", "Referer", "Date", "via", "WarnIng");

    @org.junit.jupiter.api.Test
    public void testFormerlyRestricted()  throws URISyntaxException {
        URI uri = new URI("http://localhost:80/test/");
        URI otherURI = new URI("http://www.foo.com/test/");
        for (String header : FORMERLY_RESTRICTED) {
            HttpRequest req = HttpRequest.newBuilder(uri)
                .header(header, otherURI.toString())
                .GET()
                .build();
        }
    }

    private static final Set<String> RESTRICTED = Set.of("connection", "content-length",
            "expect", "host", "upgrade", "Connection", "Content-Length",
            "eXpect", "hosT", "upgradE", "CONNection", "CONTENT-LENGTH",
            "EXPECT", "Host", "Upgrade");

    interface WithHeader {
        HttpRequest.Builder withHeader(HttpRequest.Builder builder, String name, String value);
    }

    @org.junit.jupiter.api.Test
    public void testRestricted()  throws URISyntaxException {
        URI uri = new URI("http://localhost:80/test/");
        Map<String, WithHeader> lambdas = Map.of(
                "Builder::header",    HttpRequest.Builder::header,
                "Builder::headers",   (b, n, v) -> b.headers(n,v),
                "Builder::setHeader", HttpRequest.Builder::setHeader
                );
        for (Map.Entry<String, WithHeader> e : lambdas.entrySet()) {
            System.out.println("Testing restricted headers with " + e.getKey());
            WithHeader f = e.getValue();
            for (String name : RESTRICTED) {
                String value = name + "-value";
                HttpRequest req = f.withHeader(HttpRequest.newBuilder(uri)
                        .GET(), "x-" + name, value).build();
                String v = req.headers().firstValue("x-" + name).orElseThrow(
                        () -> new RuntimeException("header x-" + name + " not set"));
                ValueAssertions.assertValueEquals(v, value);
                try {
                    f.withHeader(HttpRequest.newBuilder(uri)
                            .GET(), name, value).build();
                    throw new RuntimeException("Expected IAE not thrown for " + name);
                } catch (IllegalArgumentException x) {
                    System.out.println("Got expected IAE for " + name + ": " + x);
                }
            }
        }
    }


    @org.junit.jupiter.api.Test
    public void testCopy() {
        HttpRequest.Builder builder = newBuilder(uri).expectContinue(true)
                                                     .header("A", "B")
                                                     .POST(BodyPublishers.ofString(""))
                                                     .timeout(ofSeconds(30))
                                                     .version(HTTP_1_1);
        HttpRequest.Builder copy = builder.copy();
        Assertions.assertTrue(builder != copy);

        // modify the original builder before building from the copy
        builder.GET().timeout(ofSeconds(5)).version(HTTP_2).setHeader("A", "C");

        HttpRequest copyRequest = copy.build();
        ValueAssertions.assertValueEquals(copyRequest.uri(), uri);
        ValueAssertions.assertValueEquals(copyRequest.expectContinue(), true);
        ValueAssertions.assertValueEquals(copyRequest.headers().map().get("A"), List.of("B"));
        ValueAssertions.assertValueEquals(copyRequest.method(), "POST");
        ValueAssertions.assertValueEquals(copyRequest.bodyPublisher().isPresent(), true);
        ValueAssertions.assertValueEquals(copyRequest.timeout().get(), ofSeconds(30));
        Assertions.assertTrue(copyRequest.version().isPresent());
        ValueAssertions.assertValueEquals(copyRequest.version().get(), HTTP_1_1);

        // lazy set URI ( maybe builder as a template )
        copyRequest = newBuilder().copy().uri(uri).build();
        ValueAssertions.assertValueEquals(copyRequest.uri(), uri);

        builder = newBuilder().header("C", "D");
        copy = builder.copy();
        copy.uri(uri);
        copyRequest = copy.build();
        ValueAssertions.assertValueEquals(copyRequest.uri(), uri);
        ValueAssertions.assertValueEquals(copyRequest.headers().firstValue("C").get(), "D");
    }

    @org.junit.jupiter.api.Test
    public void testTimeout() {
        HttpRequest.Builder builder = newBuilder(uri);
        Assertions.assertThrows(IAE, () -> builder.timeout(ZERO));
        Assertions.assertThrows(IAE, () -> builder.timeout(ofSeconds(0)));
        Assertions.assertThrows(IAE, () -> builder.timeout(ofSeconds(-1)));
        Assertions.assertThrows(IAE, () -> builder.timeout(ofNanos(-100)));
        ValueAssertions.assertValueEquals(builder.timeout(ofNanos(15)).build().timeout().get(), ofNanos(15));
        ValueAssertions.assertValueEquals(builder.timeout(ofSeconds(50)).build().timeout().get(), ofSeconds(50));
        ValueAssertions.assertValueEquals(builder.timeout(ofMinutes(30)).build().timeout().get(), ofMinutes(30));
    }

    @org.junit.jupiter.api.Test
    public void testExpect() {
        HttpRequest.Builder builder = newBuilder(uri);
        ValueAssertions.assertValueEquals(builder.build().expectContinue(), false);
        ValueAssertions.assertValueEquals(builder.expectContinue(true).build().expectContinue(), true);
        ValueAssertions.assertValueEquals(builder.expectContinue(false).build().expectContinue(), false);
        ValueAssertions.assertValueEquals(builder.expectContinue(true).build().expectContinue(), true);
    }

    @org.junit.jupiter.api.Test
    public void testEquals() {
        ValueAssertions.assertValueNotEquals(newBuilder(URI.create("http://foo.com")),
                        newBuilder(URI.create("http://bar.com")));

        HttpRequest.Builder builder = newBuilder(uri);
        ValueAssertions.assertValueEquals(builder.build(), builder.build());
        ValueAssertions.assertValueEquals(builder.build(), newBuilder(uri).build());

        builder.POST(BodyPublishers.noBody());
        ValueAssertions.assertValueEquals(builder.build(), builder.build());
        ValueAssertions.assertValueEquals(builder.build(), newBuilder(uri).POST(BodyPublishers.noBody()).build());
        ValueAssertions.assertValueEquals(builder.build(), newBuilder(uri).POST(BodyPublishers.ofString("")).build());
        ValueAssertions.assertValueNotEquals(builder.build(), newBuilder(uri).build());
        ValueAssertions.assertValueNotEquals(builder.build(), newBuilder(uri).GET().build());
        ValueAssertions.assertValueNotEquals(builder.build(), newBuilder(uri).PUT(BodyPublishers.noBody()).build());

        builder = newBuilder(uri).header("x", "y");
        ValueAssertions.assertValueEquals(builder.build(), builder.build());
        ValueAssertions.assertValueEquals(builder.build(), newBuilder(uri).header("x", "y").build());
        ValueAssertions.assertValueNotEquals(builder.build(), newBuilder(uri).header("x", "Z").build());
        ValueAssertions.assertValueNotEquals(builder.build(), newBuilder(uri).header("z", "y").build());
    }
}
