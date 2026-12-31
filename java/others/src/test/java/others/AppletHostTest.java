// SPDX-License-Identifier: Apache-2.0
package others;

import java.applet.*;
import java.awt.*;
import java.awt.image.BufferedImage;
import java.beans.*;
import java.beans.beancontext.*;
import java.io.*;
import java.net.*;
import java.nio.file.*;
import java.util.*;
import java.util.List;
import javax.accessibility.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"removal", "deprecation"})
public class AppletHostTest {
    public static class Panel extends Applet {
        final List<String> events = new ArrayList<>();
        public void init() { super.init(); events.add("init:" + getWidth() + ":" + getParameter("mode")); }
        public void start() { super.start(); events.add("start"); }
        public void stop() { super.stop(); events.add("stop"); }
        public void destroy() { super.destroy(); events.add("destroy"); }
        class Access extends AccessibleApplet {
            Access() { super(); }
            AccessibleStateSet states() { return super.getAccessibleStateSet(); }
        }
    }

    static class Clip implements AudioClip {
        int plays;
        public void play() { plays++; }
        public void stop() { plays = 0; }
        public void loop() { plays++; }
    }

    static class Host implements AppletStub, AppletContext, AppletInitializer {
        final URL document = URI.create("file:/example/pages/index.html").toURL();
        final URL code = URI.create("file:/example/classes/").toURL();
        final BufferedImage icon = new BufferedImage(2, 3, BufferedImage.TYPE_INT_RGB);
        final Clip clip = new Clip();
        final Map<String, InputStream> streams = new HashMap<>();
        final List<Dimension> sizes = new ArrayList<>();
        Applet panel;
        boolean active;
        URL last;
        String target, status;
        Host() throws Exception {}
        public void initialize(Applet applet, BeanContext beans) {
            InvocationEvidence.callback();
            assertFalse(beans.contains(applet));
            panel = applet;
            applet.setStub(this);
        }
        public void activate(Applet applet) {
            InvocationEvidence.callback();
            assertSame(panel, applet);
            active = true;
            applet.start();
        }
        public boolean isActive() { return active; }
        public URL getDocumentBase() { return document; }
        public URL getCodeBase() { return code; }
        public String getParameter(String key) { return "mode".equals(key) ? "preview" : null; }
        public AppletContext getAppletContext() { return this; }
        public void appletResize(int w, int h) { sizes.add(new Dimension(w, h)); }
        public AudioClip getAudioClip(URL url) { last = url; return clip; }
        public Image getImage(URL url) { last = url; return icon; }
        public Applet getApplet(String name) { return "preview".equals(name) ? panel : null; }
        public Enumeration<Applet> getApplets() { return Collections.enumeration(List.of(panel)); }
        public void showDocument(URL url) { showDocument(url, "_self"); }
        public void showDocument(URL url, String name) { last = url; target = name; }
        public void showStatus(String text) { status = text; }
        public void setStream(String key, InputStream data) {
            if (data == null) streams.remove(key);
            else streams.put(key, data);
        }
        public InputStream getStream(String key) { return streams.get(key); }
        public Iterator<String> getStreamKeys() { return streams.keySet().iterator(); }
    }

    public static void main(String[] args) throws Exception {
        var host = new Host();
        var beans = new BeanContextSupport();
        var panel = (Panel) Beans.instantiate(Panel.class.getClassLoader(), Panel.class.getName(), beans, host);
        assertTrue(beans.contains(panel));
        assertEquals(List.of("init:100:preview", "start"), panel.events);
        Applet applet = panel;
        AppletStub stub = host;
        assertTrue(stub.isActive());
        assertTrue(applet.isActive());
        assertTrue(applet.isValidateRoot());
        assertNull(applet.getAppletInfo());
        assertNull(applet.getParameterInfo());
        assertEquals(stub.getParameter("mode"), applet.getParameter("mode"));
        assertNull(applet.getParameter("other"));
        assertEquals(stub.getDocumentBase(), applet.getDocumentBase());
        assertEquals(stub.getCodeBase(), applet.getCodeBase());
        applet.setLocale(Locale.JAPAN);
        assertEquals(Locale.JAPAN, applet.getLocale());
        var access = panel.new Access();
        assertTrue(access.states().contains(AccessibleState.ACTIVE));
        assertEquals(AccessibleRole.FRAME, access.getAccessibleRole());
        host.sizes.clear();
        applet.resize(120, 80);
        applet.resize(120, 80);
        assertEquals(List.of(new Dimension(120, 80)), host.sizes);
        stub.appletResize(7, 11);
        assertEquals(new Dimension(7, 11), host.sizes.getLast());
        assertEquals(new Dimension(120, 80), panel.getSize());

        AppletContext context = applet.getAppletContext();
        assertSame(stub.getAppletContext(), context);
        assertSame(panel, context.getApplet("preview"));
        assertNull(context.getApplet("missing"));
        assertEquals(List.of(panel), Collections.list(context.getApplets()));
        assertSame(context.getImage(host.code), applet.getImage(host.code));
        assertSame(host.icon, applet.getImage(host.document, "../art/logo.png"));
        assertEquals("/example/art/logo.png", host.last.getPath());
        assertSame(context.getAudioClip(host.code), applet.getAudioClip(host.code));
        assertSame(host.clip, applet.getAudioClip(host.code, "signal.wav"));
        assertEquals("/example/classes/signal.wav", host.last.getPath());
        applet.play(host.document);
        applet.play(host.code, "next.wav");
        assertEquals(2, host.clip.plays);
        assertEquals("/example/classes/next.wav", host.last.getPath());
        var missing = Applet.newAudioClip(Path.of(args[0], "absent.wav").toUri().toURL());
        assertDoesNotThrow(missing::stop);

        context.showDocument(host.code);
        assertEquals("_self", host.target);
        context.showDocument(host.document, "details");
        assertSame(host.document, host.last);
        assertEquals("details", host.target);
        context.showStatus("loading");
        assertEquals("loading", host.status);
        applet.showStatus("ready");
        assertEquals("ready", host.status);
        context.setStream("page", new ByteArrayInputStream(new byte[]{8, 9}));
        assertEquals("page", context.getStreamKeys().next());
        assertEquals(8, context.getStream("page").read());
        assertEquals(9, context.getStream("page").read());
        context.setStream("page", null);
        assertFalse(context.getStreamKeys().hasNext());
        assertNull(context.getStream("page"));
        host.active = false;
        applet.stop();
        assertFalse(applet.isActive());
        applet.destroy();
        assertEquals(List.of("init:100:preview", "start", "stop", "destroy"), panel.events);
        System.out.println("probe complete");
    }

    @Test void beanHostConnectsTheStubBeforeInitializationAndStartsAfterSizing(@TempDir Path dir) throws Exception {
        DesktopProbe.run(AppletHostTest.class, dir, false);
    }
}
