/*
 * Copyright (c) 2024 Oracle and/or its affiliates. All rights reserved.
 *
 * This program and the accompanying materials are made available under the
 * terms of the Eclipse Public License v. 2.0, which is available at
 * http://www.eclipse.org/legal/epl-2.0.
 *
 * This Source Code may also be made available under the following Secondary
 * Licenses when the conditions for such availability set forth in the
 * Eclipse Public License v. 2.0 are satisfied: GNU General Public License,
 * version 2 with the GNU Classpath Exception, which is available at
 * https://www.gnu.org/software/classpath/license.html.
 *
 * SPDX-License-Identifier: EPL-2.0 OR GPL-2.0 WITH Classpath-exception-2.0
 */

package com.sun.ts.tests.jsonp.api.patchtests;

import java.net.InetAddress;
import java.net.ServerSocket;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.Duration;
import org.glassfish.embeddable.GlassFishProperties;
import org.glassfish.embeddable.GlassFishRuntime;
import org.junit.jupiter.api.Tag;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

import static org.junit.jupiter.api.Assertions.assertEquals;

@Tag("platform")
@Tag("jsonp")
public class PatchServletTest {
    @Test
    void jsonCreatePatch() throws Exception {
        new PatchCreate().test().eval();
    }

    @Test
    @org.junit.jupiter.api.condition.EnabledIfSystemProperty(
            named = "unjw.reference", matches = "true",
            disabledReason = "Requires an embedded GlassFish server in the test JVM")
    void jsonCreatePatch11Test(@TempDir Path directory) throws Exception {
        Path war = directory.resolve("patch");
        Path classes = war.resolve("WEB-INF/classes");
        Path api = Path.of(getClass().getProtectionDomain().getCodeSource().getLocation().toURI())
                .resolve("com/sun/ts/tests/jsonp/api");
        try (var files = Files.walk(api)) {
            for (Path file : files.filter(Files::isRegularFile).toList()) {
                if (!file.getParent().endsWith("common")
                        && !file.getFileName().toString().matches("Patch(Endpoint|Create)[.]class")) continue;
                Path target = classes.resolve("com/sun/ts/tests/jsonp/api").resolve(api.relativize(file));
                Files.createDirectories(target.getParent());
                Files.copy(file, target);
            }
        }
        int port;
        try (var socket = new ServerSocket(0, 1, InetAddress.getByName("127.0.0.1"))) {
            port = socket.getLocalPort();
        }
        var properties = new GlassFishProperties();
        properties.setPort("http-listener", port);
        properties.setProperty("embedded.tmpdir", directory.toString());
        var runtime = GlassFishRuntime.bootstrap();
        try {
            var server = runtime.newGlassFish(properties);
            server.start();
            try {
                server.getDeployer().deploy(war.toFile(), "--contextroot=patch");
                var request = HttpRequest.newBuilder(URI.create("http://127.0.0.1:" + port + "/patch/check"))
                        .timeout(Duration.ofSeconds(30)).build();
                try (var client = HttpClient.newHttpClient()) {
                    var result = client.send(request, HttpResponse.BodyHandlers.ofString());
                    assertEquals(200, result.statusCode(), result.body());
                    assertEquals("patch verified", result.body());
                }
            } finally {
                server.stop();
            }
        } finally {
            runtime.shutdown();
        }
    }
}
