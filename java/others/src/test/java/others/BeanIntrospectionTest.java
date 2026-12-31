// SPDX-License-Identifier: Apache-2.0
package others;

import java.awt.Rectangle;
import java.awt.image.BufferedImage;
import java.beans.*;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class BeanIntrospectionTest {
    public static class Widget {
        private String caption;
        @BeanProperty(preferred = true, required = true, visualUpdate = true, description = "Toolbar label")
        public String getCaption() { return caption; }
        public void setCaption(String text) { caption = text; }
        @Transient public int getLength() { return caption == null ? 0 : caption.length(); }
        public void accept(String text) { setCaption(text); }
    }

    public static class WidgetBeanInfo extends SimpleBeanInfo {}

    @Test void unspecifiedBeanInfoFallsBackToAnnotatedAccessors() throws Exception {
        var defaults = new WidgetBeanInfo();
        assertNull(defaults.getBeanDescriptor());
        assertNull(defaults.getPropertyDescriptors());
        assertEquals(-1, defaults.getDefaultPropertyIndex());
        assertNull(defaults.getEventSetDescriptors());
        assertEquals(-1, defaults.getDefaultEventIndex());
        assertNull(defaults.getMethodDescriptors());
        assertNull(defaults.getAdditionalBeanInfo());
        assertNull(defaults.getIcon(BeanInfo.ICON_COLOR_16x16));

        var info = Introspector.getBeanInfo(Widget.class, Object.class);
        assertEquals(Widget.class, info.getBeanDescriptor().getBeanClass());
        var properties = new HashMap<String, PropertyDescriptor>();
        for (var property : info.getPropertyDescriptors()) properties.put(property.getName(), property);
        assertEquals(Set.of("caption", "length"), properties.keySet());
        var caption = properties.get("caption");
        var metadata = caption.getReadMethod().getAnnotation(BeanProperty.class);
        assertEquals(metadata.description(), caption.getShortDescription());
        assertEquals(metadata.preferred(), caption.isPreferred());
        assertEquals(metadata.required(), caption.getValue("required"));
        assertEquals(metadata.visualUpdate(), caption.getValue("visualUpdate"));
        FeatureDescriptor feature = caption;
        assertTrue(feature.toString().contains("name=caption"));
        var length = properties.get("length");
        assertEquals(length.getReadMethod().getAnnotation(Transient.class).value(), length.getValue("transient"));
        var widget = new Widget();
        caption.getWriteMethod().invoke(widget, "save");
        assertEquals(4, length.getReadMethod().invoke(widget));
    }

    private static class Editor extends PropertyEditorSupport implements Customizer {
        public void setObject(Object component) { setValue(component); }
    }

    @Test void customizerStopsNotifyingAfterRemovalAndLeavesPaintingToTheHost() {
        PropertyEditorSupport editor = new Editor();
        Customizer customizer = (Customizer) editor;
        var sources = new ArrayList<Object>();
        PropertyChangeListener listener = event -> sources.add(event.getSource());
        customizer.addPropertyChangeListener(listener);
        customizer.setObject(new Widget());
        customizer.removePropertyChangeListener(listener);
        customizer.setObject(null);
        assertEquals(List.of(editor), sources);
        assertNull(editor.getValue());
        assertFalse(editor.isPaintable());
        var canvas = new BufferedImage(2, 2, BufferedImage.TYPE_INT_ARGB);
        var graphics = canvas.createGraphics();
        try {
            editor.paintValue(graphics, new Rectangle(0, 0, 2, 2));
            assertArrayEquals(new int[4], canvas.getRGB(0, 0, 2, 2, null, 0, 2));
        } finally {
            graphics.dispose();
        }
    }

    @Test void namedListenerExtractsTheNewValueOnlyForTheSelectedCallback() throws Exception {
        var widget = new Widget();
        var handler = new EventHandler(widget, "accept", "newValue", "propertyChange");
        var event = new PropertyChangeEvent(widget, "caption", "open", "close");
        var listener = PropertyChangeListener.class.getMethod("propertyChange", PropertyChangeEvent.class);
        var veto = VetoableChangeListener.class.getMethod("vetoableChange", PropertyChangeEvent.class);
        handler.invoke(widget, veto, new Object[]{event});
        assertNull(widget.getCaption());
        handler.invoke(widget, listener, new Object[]{event});
        assertEquals("close", widget.getCaption());
        var proxy = EventHandler.create(VetoableChangeListener.class, widget, "accept", "oldValue");
        proxy.vetoableChange(event);
        assertEquals("open", widget.getCaption());
    }
}
