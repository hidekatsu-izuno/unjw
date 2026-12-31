// SPDX-License-Identifier: Apache-2.0
package others.binding;

import java.util.*;
import javax.xml.datatype.XMLGregorianCalendar;
import jakarta.xml.bind.annotation.*;
import jakarta.xml.bind.annotation.adapters.XmlAdapter;

@XmlRootElement(name = "inventory")
@XmlAccessorType(XmlAccessType.FIELD)
public class Inventory {
    public record Code(String text) {}

    public static class CodeAdapter extends XmlAdapter<String, Code> {
        public CodeAdapter() { super(); }
        public Code unmarshal(String text) { return new Code(text.substring(2)); }
        public String marshal(Code value) { return "C-" + value.text(); }
    }

    public static class Item {
        @XmlID @XmlAttribute(name = "id", namespace = "", required = true)
        public String id;
        @XmlValue public String label;
    }

    @XmlAttribute(name = "code", namespace = "", required = true)
    public Code code;
    @XmlElementWrapper(name = "items", namespace = "urn:stock", required = true, nillable = true)
    @XmlElement(name = "item")
    public List<Item> items;
    @XmlIDREF public Item featured;
    @XmlList public List<Integer> quantities;
    @XmlTransient public String cache;
    @XmlAnyAttribute public Map<javax.xml.namespace.QName, String> extra = new LinkedHashMap<>();
    public XMLGregorianCalendar date;
}
