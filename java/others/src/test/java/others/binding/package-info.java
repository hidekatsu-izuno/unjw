// SPDX-License-Identifier: Apache-2.0
@jakarta.xml.bind.annotation.XmlSchema(
        namespace = "urn:stock",
        xmlns = @jakarta.xml.bind.annotation.XmlNs(prefix = "stk", namespaceURI = "urn:stock"),
        elementFormDefault = jakarta.xml.bind.annotation.XmlNsForm.QUALIFIED,
        attributeFormDefault = jakarta.xml.bind.annotation.XmlNsForm.UNQUALIFIED)
@jakarta.xml.bind.annotation.XmlSchemaTypes({
        @jakarta.xml.bind.annotation.XmlSchemaType(name = "date", type = javax.xml.datatype.XMLGregorianCalendar.class)
})
@jakarta.xml.bind.annotation.adapters.XmlJavaTypeAdapters({
        @jakarta.xml.bind.annotation.adapters.XmlJavaTypeAdapter(value = others.binding.Inventory.CodeAdapter.class,
                type = others.binding.Inventory.Code.class)
})
package others.binding;
