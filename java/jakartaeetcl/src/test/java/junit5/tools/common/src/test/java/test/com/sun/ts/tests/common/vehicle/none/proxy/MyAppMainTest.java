package test.com.sun.ts.tests.common.vehicle.none.proxy;

import com.sun.ts.tests.common.vehicle.none.proxy.AppClient;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Properties;

public class MyAppMainTest {
    static class MyAppMain extends AppClient<IExample, ExampleProxyHandler> {}

    @Test
    public void testMain(@TempDir Path directory) throws IOException {
        Properties props = new Properties();
        props.setProperty("webHostServer", "localhost");
        props.setProperty("webHostPort", "8191");
        Path tmpPath = directory.resolve("ts.jte");
        try (var writer = Files.newBufferedWriter(tmpPath)) {
            props.store(writer, "MyAppMainTest.testMain");
        }
        String[] args = {"-x", "-t", "test1", "-p", tmpPath.toAbsolutePath().toString()};
        new MyAppMain().run(args);
    }
}
