// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.StringReader;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;
import java.util.stream.IntStream;
import org.w3c.dom.*;
import org.w3c.dom.bootstrap.DOMImplementationRegistry;
import org.w3c.dom.events.*;
import org.w3c.dom.ls.*;
import org.w3c.dom.views.AbstractView;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class DomAdapterTest {
    record Sources(DOMImplementationRegistry registry) implements DOMImplementationSource {
        public DOMImplementation getDOMImplementation(String features) {
            return registry.getDOMImplementation(features);
        }
        public DOMImplementationList getDOMImplementationList(String features) {
            return registry.getDOMImplementationList(features);
        }
    }

    record Names(NamedNodeMap attributes) implements NameList {
        public int getLength() { return attributes.getLength(); }
        public String getName(int index) {
            var node = attributes.item(index);
            return node == null ? null : node.getLocalName();
        }
        public String getNamespaceURI(int index) {
            var node = attributes.item(index);
            return node == null ? null : node.getNamespaceURI();
        }
        public boolean contains(String name) {
            return IntStream.range(0, getLength()).anyMatch(i -> Objects.equals(name, getName(i)));
        }
        public boolean containsNS(String uri, String name) {
            return attributes.getNamedItemNS(uri, name) != null;
        }
    }

    @Test void sourceSelectionAndLiveNameLookupRespectNamespaceBoundaries() throws Exception {
        DOMImplementationSource source = new Sources(DOMImplementationRegistry.newInstance());
        assertNull(source.getDOMImplementation("UnknownFeature 9.0"));
        var implementations = source.getDOMImplementationList("Core 3.0");
        assertTrue(implementations.getLength() > 0);
        assertNull(implementations.item(implementations.getLength()));
        var doc = source.getDOMImplementation("Core 3.0").createDocument(null, "root", null);
        var root = doc.getDocumentElement();
        NameList names = new Names(root.getAttributes());
        assertFalse(names.contains("key"));
        root.setAttributeNS("urn:first", "a:key", "one");
        root.setAttributeNS("urn:second", "b:key", "two");
        assertEquals(2, names.getLength());
        root.removeAttributeNS("urn:first", "key");
        assertTrue(names.contains("key"));
        assertFalse(names.containsNS("urn:first", "key"));
        assertTrue(names.containsNS("urn:second", "key"));
        assertEquals("key", names.getName(0));
        assertEquals("urn:second", names.getNamespaceURI(0));
        assertNull(names.getName(1));
        assertNull(names.getNamespaceURI(1));
    }

    // The JDK parser is synchronous. Attach progress to actual Reader consumption.
    static class Notice implements Event {
        final Event event;
        Notice(Document doc, String type) {
            event = ((DocumentEvent) doc).createEvent("Events");
            event.initEvent(type, false, false);
        }
        public void initEvent(String type, boolean bubbles, boolean cancel) { event.initEvent(type, bubbles, cancel); }
        public String getType() { return event.getType(); }
        public EventTarget getTarget() { return event.getTarget(); }
        public EventTarget getCurrentTarget() { return event.getCurrentTarget(); }
        public short getEventPhase() { return event.getEventPhase(); }
        public boolean getBubbles() { return event.getBubbles(); }
        public boolean getCancelable() { return event.getCancelable(); }
        public long getTimeStamp() { return event.getTimeStamp(); }
        public void stopPropagation() { event.stopPropagation(); }
        public void preventDefault() { event.preventDefault(); }
    }

    static class Progress extends Notice implements LSProgressEvent {
        final LSInput input;
        final int total;
        int position;
        Progress(Document doc, LSInput input, int total) {
            super(doc, "progress");
            this.input = input;
            this.total = total;
        }
        public LSInput getInput() { return input; }
        public int getPosition() { return position; }
        public int getTotalSize() { return total; }
    }

    static class Loaded extends Notice implements LSLoadEvent {
        final Document parsed;
        final LSInput input;
        Loaded(Document source, Document parsed, LSInput input) {
            super(source, "load");
            this.parsed = parsed;
            this.input = input;
        }
        public Document getNewDocument() { return parsed; }
        public LSInput getInput() { return input; }
    }

    @Test void chunkedParserReportsConsumedCharactersBeforeTheLoadedDocument() throws Exception {
        var impl = DOMImplementationRegistry.newInstance().getDOMImplementation("LS 3.0");
        var ls = (DOMImplementationLS) impl;
        var parser = ls.createLSParser(DOMImplementationLS.MODE_SYNCHRONOUS, null);
        var input = ls.createLSInput();
        String xml = "<doc>東京 &amp; Rome</doc>";
        var source = DOMImplementationRegistry.newInstance().getDOMImplementation("Events 2.0")
                .createDocument(null, "source", null);
        var progress = new Progress(source, input, xml.length());
        var counts = new ArrayList<Integer>();
        EventListener listener = event -> {
            if (event instanceof LSProgressEvent update) {
                assertSame(input, update.getInput());
                assertEquals(xml.length(), update.getTotalSize());
                assertTrue(update.getPosition() <= update.getTotalSize());
                counts.add(update.getPosition());
            } else {
                var load = assertInstanceOf(LSLoadEvent.class, event);
                assertSame(input, load.getInput());
                assertEquals(xml.length(), counts.getLast());
                assertEquals("東京 & Rome", load.getNewDocument().getDocumentElement().getTextContent());
            }
        };
        input.setCharacterStream(new StringReader(xml) {
            public int read(char[] data, int offset, int length) throws java.io.IOException {
                int count = super.read(data, offset, Math.min(length, 4));
                if (count > 0) {
                    progress.position += count;
                    listener.handleEvent(progress);
                }
                return count;
            }
        });
        listener.handleEvent(new Loaded(source, parser.parse(input), input));
        assertTrue(counts.size() > 1);
        for (int i = 1; i < counts.size(); i++) assertTrue(counts.get(i) > counts.get(i - 1));
    }

    // Translate between the DOM's zero-based button numbers and AWT's one-based numbers.
    static class Pointer extends Notice implements MouseEvent {
        AbstractView view;
        int detail;
        java.awt.event.MouseEvent awt;
        EventTarget related;

        Pointer(Document doc) { super(doc, "click"); }
        public void initUIEvent(String type, boolean bubbles, boolean cancel, AbstractView view, int detail) {
            initEvent(type, bubbles, cancel);
            this.view = view;
            this.detail = detail;
        }
        public void initMouseEvent(String type, boolean bubbles, boolean cancel, AbstractView view, int detail,
                                   int sx, int sy, int x, int y, boolean ctrl, boolean alt, boolean shift,
                                   boolean meta, short button, EventTarget related) {
            initUIEvent(type, bubbles, cancel, view, detail);
            this.related = related;
            int modifiers = (ctrl ? java.awt.event.InputEvent.CTRL_DOWN_MASK : 0)
                    | (alt ? java.awt.event.InputEvent.ALT_DOWN_MASK : 0)
                    | (shift ? java.awt.event.InputEvent.SHIFT_DOWN_MASK : 0)
                    | (meta ? java.awt.event.InputEvent.META_DOWN_MASK : 0);
            awt = new java.awt.event.MouseEvent(new java.awt.Canvas(), java.awt.event.MouseEvent.MOUSE_CLICKED,
                    getTimeStamp(), modifiers, x, y, sx, sy, detail, false, button + 1);
        }
        public AbstractView getView() { return view; }
        public int getDetail() { return detail; }
        public int getScreenX() { return awt.getXOnScreen(); }
        public int getScreenY() { return awt.getYOnScreen(); }
        public int getClientX() { return awt.getX(); }
        public int getClientY() { return awt.getY(); }
        public boolean getCtrlKey() { return awt.isControlDown(); }
        public boolean getAltKey() { return awt.isAltDown(); }
        public boolean getShiftKey() { return awt.isShiftDown(); }
        public boolean getMetaKey() { return awt.isMetaDown(); }
        public short getButton() { return (short) (awt.getButton() - 1); }
        public EventTarget getRelatedTarget() { return related; }
    }

    @Test void reinitializedPointerBubblesFromTheClickedNodeWithClientAndScreenCoordinates() throws Exception {
        var impl = DOMImplementationRegistry.newInstance().getDOMImplementation("Events 2.0");
        var doc = impl.createDocument(null, "root", null);
        var child = doc.createElement("child");
        doc.getDocumentElement().appendChild(child);
        var adapter = new Pointer(doc);
        AbstractView view = () -> null;
        UIEvent ui = adapter;
        ui.initUIEvent("focus", false, false, null, 0);
        assertFalse(ui.getBubbles());
        assertNull(ui.getView());
        MouseEvent mouse = adapter;
        EventTarget parent = (EventTarget) doc.getDocumentElement();
        mouse.initMouseEvent("click", true, true, view, 2, 106, 203, 6, 3,
                true, false, true, false, (short) 0, parent);
        var phases = new ArrayList<Short>();
        parent.addEventListener("click", event -> phases.add(event.getEventPhase()), false);
        ((EventTarget) child).dispatchEvent(adapter.event);
        assertEquals(List.of(Event.BUBBLING_PHASE), phases);
        assertSame(child, mouse.getTarget());
        assertSame(parent, mouse.getRelatedTarget());
        assertSame(view, ui.getView());
        assertEquals(2, ui.getDetail());
        assertEquals(2, adapter.awt.getClickCount());
        assertEquals(100, mouse.getScreenX() - mouse.getClientX());
        assertEquals(200, mouse.getScreenY() - mouse.getClientY());
        assertTrue(mouse.getCtrlKey());
        assertTrue(mouse.getShiftKey());
        assertFalse(mouse.getAltKey());
        assertFalse(mouse.getMetaKey());
        assertEquals(0, mouse.getButton());
        assertEquals(java.awt.event.MouseEvent.BUTTON1, adapter.awt.getButton());
    }
}
