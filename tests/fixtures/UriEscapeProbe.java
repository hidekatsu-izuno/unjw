import java.net.URI;
import java.net.URISyntaxException;

public class UriEscapeProbe {
    private static void check(String value) {
        try {
            URI uri = new URI(value);
            System.out.println(uri.getUserInfo() + " | " + uri.getAuthority() + " | " + uri.getPath());
        } catch (URISyntaxException e) {
            System.out.println(e.getReason() + " | " + e.getIndex());
        }
        try {
            URI.create(value);
        } catch (IllegalArgumentException e) {
            System.out.println(e.getCause().getClass().getName());
        }
    }

    public static void main(String[] args) throws Exception {
        for (String s : new String[] {
            "http://[x%]@example.org/",
            "http://a[x%q]@example.org/",
            "http://user]@example.org/",
            "http://[::1]@example.org/",
            "http://[::1%eth0]@example.org/",
            "http://[x%@example.org/",
            "http://a[b@host/",
            "http://u%xx@host/",
            "http://u%5B%25%5D@[::1%eth0]/%25",
            "http://😀[a%]@example.org/",
            "/😀%",
            "/字%f",
            "/%GG",
            "/%FF/%F0%9F%98%80"
        }) check(s);
        URI base = new URI("http://u%25@[fe80::1%eth0]/a/");
        URI result = base.resolve("../%E5%AD%97?q=%25#%23");
        System.out.println(result.getUserInfo() + " | " + result.getAuthority() + " | "
                + result.getPath() + " | " + result.getQuery() + " | " + result.getFragment());
    }
}
