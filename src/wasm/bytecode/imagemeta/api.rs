use super::*;
pub(super) fn entries(k: Class) -> &'static [(&'static str, &'static str, u16)] {
    match k {
        Metadata => &[
            ("<init>", "()V", 4),
            (
                "<init>",
                "(ZLjava/lang/String;Ljava/lang/String;[Ljava/lang/String;[Ljava/lang/String;)V",
                4,
            ),
            ("isStandardMetadataFormatSupported", "()Z", 1),
            ("isReadOnly", "()Z", 1025),
            ("getNativeMetadataFormatName", "()Ljava/lang/String;", 1),
            ("getExtraMetadataFormatNames", "()[Ljava/lang/String;", 1),
            ("getMetadataFormatNames", "()[Ljava/lang/String;", 1),
            (
                "getMetadataFormat",
                "(Ljava/lang/String;)Ljavax/imageio/metadata/IIOMetadataFormat;",
                1,
            ),
            ("getAsTree", "(Ljava/lang/String;)Lorg/w3c/dom/Node;", 1025),
            ("mergeTree", "(Ljava/lang/String;Lorg/w3c/dom/Node;)V", 1025),
            (
                "getStandardChromaNode",
                "()Ljavax/imageio/metadata/IIOMetadataNode;",
                4,
            ),
            (
                "getStandardCompressionNode",
                "()Ljavax/imageio/metadata/IIOMetadataNode;",
                4,
            ),
            (
                "getStandardDataNode",
                "()Ljavax/imageio/metadata/IIOMetadataNode;",
                4,
            ),
            (
                "getStandardDimensionNode",
                "()Ljavax/imageio/metadata/IIOMetadataNode;",
                4,
            ),
            (
                "getStandardDocumentNode",
                "()Ljavax/imageio/metadata/IIOMetadataNode;",
                4,
            ),
            (
                "getStandardTextNode",
                "()Ljavax/imageio/metadata/IIOMetadataNode;",
                4,
            ),
            (
                "getStandardTileNode",
                "()Ljavax/imageio/metadata/IIOMetadataNode;",
                4,
            ),
            (
                "getStandardTransparencyNode",
                "()Ljavax/imageio/metadata/IIOMetadataNode;",
                4,
            ),
            (
                "getStandardTree",
                "()Ljavax/imageio/metadata/IIOMetadataNode;",
                20,
            ),
            ("setFromTree", "(Ljava/lang/String;Lorg/w3c/dom/Node;)V", 1),
            ("reset", "()V", 1025),
            (
                "setController",
                "(Ljavax/imageio/metadata/IIOMetadataController;)V",
                1,
            ),
            (
                "getController",
                "()Ljavax/imageio/metadata/IIOMetadataController;",
                1,
            ),
            (
                "getDefaultController",
                "()Ljavax/imageio/metadata/IIOMetadataController;",
                1,
            ),
            ("hasController", "()Z", 1),
            ("activateController", "()Z", 1),
        ],
        InvalidTree => &[
            ("<init>", "(Ljava/lang/String;Lorg/w3c/dom/Node;)V", 1),
            (
                "<init>",
                "(Ljava/lang/String;Ljava/lang/Throwable;Lorg/w3c/dom/Node;)V",
                1,
            ),
            ("getOffendingNode", "()Lorg/w3c/dom/Node;", 1),
        ],
        Controller => &[("activate", "(Ljavax/imageio/metadata/IIOMetadata;)Z", 1025)],
        Format => &[
            ("getRootName", "()Ljava/lang/String;", 1025),
            (
                "canNodeAppear",
                "(Ljava/lang/String;Ljavax/imageio/ImageTypeSpecifier;)Z",
                1025,
            ),
            ("getElementMinChildren", "(Ljava/lang/String;)I", 1025),
            ("getElementMaxChildren", "(Ljava/lang/String;)I", 1025),
            (
                "getElementDescription",
                "(Ljava/lang/String;Ljava/util/Locale;)Ljava/lang/String;",
                1025,
            ),
            ("getChildPolicy", "(Ljava/lang/String;)I", 1025),
            (
                "getChildNames",
                "(Ljava/lang/String;)[Ljava/lang/String;",
                1025,
            ),
            (
                "getAttributeNames",
                "(Ljava/lang/String;)[Ljava/lang/String;",
                1025,
            ),
            (
                "getAttributeValueType",
                "(Ljava/lang/String;Ljava/lang/String;)I",
                1025,
            ),
            (
                "getAttributeDataType",
                "(Ljava/lang/String;Ljava/lang/String;)I",
                1025,
            ),
            (
                "isAttributeRequired",
                "(Ljava/lang/String;Ljava/lang/String;)Z",
                1025,
            ),
            (
                "getAttributeDefaultValue",
                "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                1025,
            ),
            (
                "getAttributeEnumerations",
                "(Ljava/lang/String;Ljava/lang/String;)[Ljava/lang/String;",
                1025,
            ),
            (
                "getAttributeMinValue",
                "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                1025,
            ),
            (
                "getAttributeMaxValue",
                "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                1025,
            ),
            (
                "getAttributeListMinLength",
                "(Ljava/lang/String;Ljava/lang/String;)I",
                1025,
            ),
            (
                "getAttributeListMaxLength",
                "(Ljava/lang/String;Ljava/lang/String;)I",
                1025,
            ),
            (
                "getAttributeDescription",
                "(Ljava/lang/String;Ljava/lang/String;Ljava/util/Locale;)Ljava/lang/String;",
                1025,
            ),
            ("getObjectValueType", "(Ljava/lang/String;)I", 1025),
            (
                "getObjectClass",
                "(Ljava/lang/String;)Ljava/lang/Class;",
                1025,
            ),
            (
                "getObjectDefaultValue",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                1025,
            ),
            (
                "getObjectEnumerations",
                "(Ljava/lang/String;)[Ljava/lang/Object;",
                1025,
            ),
            (
                "getObjectMinValue",
                "(Ljava/lang/String;)Ljava/lang/Comparable;",
                1025,
            ),
            (
                "getObjectMaxValue",
                "(Ljava/lang/String;)Ljava/lang/Comparable;",
                1025,
            ),
            ("getObjectArrayMinLength", "(Ljava/lang/String;)I", 1025),
            ("getObjectArrayMaxLength", "(Ljava/lang/String;)I", 1025),
        ],
        FormatImpl => &[
            ("<init>", "(Ljava/lang/String;I)V", 1),
            ("<init>", "(Ljava/lang/String;II)V", 1),
            ("setResourceBaseName", "(Ljava/lang/String;)V", 4),
            ("getResourceBaseName", "()Ljava/lang/String;", 4),
            ("addElement", "(Ljava/lang/String;Ljava/lang/String;I)V", 4),
            ("addElement", "(Ljava/lang/String;Ljava/lang/String;II)V", 4),
            (
                "addChildElement",
                "(Ljava/lang/String;Ljava/lang/String;)V",
                4,
            ),
            ("removeElement", "(Ljava/lang/String;)V", 4),
            (
                "addAttribute",
                "(Ljava/lang/String;Ljava/lang/String;IZLjava/lang/String;)V",
                4,
            ),
            (
                "addAttribute",
                "(Ljava/lang/String;Ljava/lang/String;IZLjava/lang/String;Ljava/util/List;)V",
                4,
            ),
            (
                "addAttribute",
                "(Ljava/lang/String;Ljava/lang/String;IZLjava/lang/String;Ljava/lang/String;Ljava/lang/String;ZZ)V",
                4,
            ),
            (
                "addAttribute",
                "(Ljava/lang/String;Ljava/lang/String;IZII)V",
                4,
            ),
            (
                "addBooleanAttribute",
                "(Ljava/lang/String;Ljava/lang/String;ZZ)V",
                4,
            ),
            (
                "removeAttribute",
                "(Ljava/lang/String;Ljava/lang/String;)V",
                4,
            ),
            (
                "addObjectValue",
                "(Ljava/lang/String;Ljava/lang/Class;ZLjava/lang/Object;)V",
                4,
            ),
            (
                "addObjectValue",
                "(Ljava/lang/String;Ljava/lang/Class;ZLjava/lang/Object;Ljava/util/List;)V",
                4,
            ),
            (
                "addObjectValue",
                "(Ljava/lang/String;Ljava/lang/Class;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Comparable;ZZ)V",
                4,
            ),
            (
                "addObjectValue",
                "(Ljava/lang/String;Ljava/lang/Class;II)V",
                4,
            ),
            ("removeObjectValue", "(Ljava/lang/String;)V", 4),
            ("getRootName", "()Ljava/lang/String;", 1),
            (
                "canNodeAppear",
                "(Ljava/lang/String;Ljavax/imageio/ImageTypeSpecifier;)Z",
                1025,
            ),
            ("getElementMinChildren", "(Ljava/lang/String;)I", 1),
            ("getElementMaxChildren", "(Ljava/lang/String;)I", 1),
            (
                "getElementDescription",
                "(Ljava/lang/String;Ljava/util/Locale;)Ljava/lang/String;",
                1,
            ),
            ("getChildPolicy", "(Ljava/lang/String;)I", 1),
            (
                "getChildNames",
                "(Ljava/lang/String;)[Ljava/lang/String;",
                1,
            ),
            (
                "getAttributeNames",
                "(Ljava/lang/String;)[Ljava/lang/String;",
                1,
            ),
            (
                "getAttributeValueType",
                "(Ljava/lang/String;Ljava/lang/String;)I",
                1,
            ),
            (
                "getAttributeDataType",
                "(Ljava/lang/String;Ljava/lang/String;)I",
                1,
            ),
            (
                "isAttributeRequired",
                "(Ljava/lang/String;Ljava/lang/String;)Z",
                1,
            ),
            (
                "getAttributeDefaultValue",
                "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                1,
            ),
            (
                "getAttributeEnumerations",
                "(Ljava/lang/String;Ljava/lang/String;)[Ljava/lang/String;",
                1,
            ),
            (
                "getAttributeMinValue",
                "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                1,
            ),
            (
                "getAttributeMaxValue",
                "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                1,
            ),
            (
                "getAttributeListMinLength",
                "(Ljava/lang/String;Ljava/lang/String;)I",
                1,
            ),
            (
                "getAttributeListMaxLength",
                "(Ljava/lang/String;Ljava/lang/String;)I",
                1,
            ),
            (
                "getAttributeDescription",
                "(Ljava/lang/String;Ljava/lang/String;Ljava/util/Locale;)Ljava/lang/String;",
                1,
            ),
            ("getObjectValueType", "(Ljava/lang/String;)I", 1),
            ("getObjectClass", "(Ljava/lang/String;)Ljava/lang/Class;", 1),
            (
                "getObjectDefaultValue",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                1,
            ),
            (
                "getObjectEnumerations",
                "(Ljava/lang/String;)[Ljava/lang/Object;",
                1,
            ),
            (
                "getObjectMinValue",
                "(Ljava/lang/String;)Ljava/lang/Comparable;",
                1,
            ),
            (
                "getObjectMaxValue",
                "(Ljava/lang/String;)Ljava/lang/Comparable;",
                1,
            ),
            ("getObjectArrayMinLength", "(Ljava/lang/String;)I", 1),
            ("getObjectArrayMaxLength", "(Ljava/lang/String;)I", 1),
            (
                "getStandardFormatInstance",
                "()Ljavax/imageio/metadata/IIOMetadataFormat;",
                9,
            ),
        ],
        Node => &[
            ("<init>", "()V", 1),
            ("<init>", "(Ljava/lang/String;)V", 1),
            ("getNodeName", "()Ljava/lang/String;", 1),
            ("getNodeValue", "()Ljava/lang/String;", 1),
            ("setNodeValue", "(Ljava/lang/String;)V", 1),
            ("getNodeType", "()S", 1),
            ("getParentNode", "()Lorg/w3c/dom/Node;", 1),
            ("getChildNodes", "()Lorg/w3c/dom/NodeList;", 1),
            ("getFirstChild", "()Lorg/w3c/dom/Node;", 1),
            ("getLastChild", "()Lorg/w3c/dom/Node;", 1),
            ("getPreviousSibling", "()Lorg/w3c/dom/Node;", 1),
            ("getNextSibling", "()Lorg/w3c/dom/Node;", 1),
            ("getAttributes", "()Lorg/w3c/dom/NamedNodeMap;", 1),
            ("getOwnerDocument", "()Lorg/w3c/dom/Document;", 1),
            (
                "insertBefore",
                "(Lorg/w3c/dom/Node;Lorg/w3c/dom/Node;)Lorg/w3c/dom/Node;",
                1,
            ),
            (
                "replaceChild",
                "(Lorg/w3c/dom/Node;Lorg/w3c/dom/Node;)Lorg/w3c/dom/Node;",
                1,
            ),
            ("removeChild", "(Lorg/w3c/dom/Node;)Lorg/w3c/dom/Node;", 1),
            ("appendChild", "(Lorg/w3c/dom/Node;)Lorg/w3c/dom/Node;", 1),
            ("hasChildNodes", "()Z", 1),
            ("cloneNode", "(Z)Lorg/w3c/dom/Node;", 1),
            ("normalize", "()V", 1),
            ("isSupported", "(Ljava/lang/String;Ljava/lang/String;)Z", 1),
            ("getNamespaceURI", "()Ljava/lang/String;", 1),
            ("getPrefix", "()Ljava/lang/String;", 1),
            ("setPrefix", "(Ljava/lang/String;)V", 1),
            ("getLocalName", "()Ljava/lang/String;", 1),
            ("getTagName", "()Ljava/lang/String;", 1),
            ("getAttribute", "(Ljava/lang/String;)Ljava/lang/String;", 1),
            (
                "getAttributeNS",
                "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                1,
            ),
            ("setAttribute", "(Ljava/lang/String;Ljava/lang/String;)V", 1),
            (
                "setAttributeNS",
                "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
                1,
            ),
            ("removeAttribute", "(Ljava/lang/String;)V", 1),
            (
                "removeAttributeNS",
                "(Ljava/lang/String;Ljava/lang/String;)V",
                1,
            ),
            (
                "getAttributeNode",
                "(Ljava/lang/String;)Lorg/w3c/dom/Attr;",
                1,
            ),
            (
                "getAttributeNodeNS",
                "(Ljava/lang/String;Ljava/lang/String;)Lorg/w3c/dom/Attr;",
                1,
            ),
            (
                "setAttributeNode",
                "(Lorg/w3c/dom/Attr;)Lorg/w3c/dom/Attr;",
                1,
            ),
            (
                "setAttributeNodeNS",
                "(Lorg/w3c/dom/Attr;)Lorg/w3c/dom/Attr;",
                1,
            ),
            (
                "removeAttributeNode",
                "(Lorg/w3c/dom/Attr;)Lorg/w3c/dom/Attr;",
                1,
            ),
            (
                "getElementsByTagName",
                "(Ljava/lang/String;)Lorg/w3c/dom/NodeList;",
                1,
            ),
            (
                "getElementsByTagNameNS",
                "(Ljava/lang/String;Ljava/lang/String;)Lorg/w3c/dom/NodeList;",
                1,
            ),
            ("hasAttributes", "()Z", 1),
            ("hasAttribute", "(Ljava/lang/String;)Z", 1),
            (
                "hasAttributeNS",
                "(Ljava/lang/String;Ljava/lang/String;)Z",
                1,
            ),
            ("getLength", "()I", 1),
            ("item", "(I)Lorg/w3c/dom/Node;", 1),
            ("getUserObject", "()Ljava/lang/Object;", 1),
            ("setUserObject", "(Ljava/lang/Object;)V", 1),
            ("setIdAttribute", "(Ljava/lang/String;Z)V", 1),
            (
                "setIdAttributeNS",
                "(Ljava/lang/String;Ljava/lang/String;Z)V",
                1,
            ),
            ("setIdAttributeNode", "(Lorg/w3c/dom/Attr;Z)V", 1),
            ("getSchemaTypeInfo", "()Lorg/w3c/dom/TypeInfo;", 1),
            (
                "setUserData",
                "(Ljava/lang/String;Ljava/lang/Object;Lorg/w3c/dom/UserDataHandler;)Ljava/lang/Object;",
                1,
            ),
            ("getUserData", "(Ljava/lang/String;)Ljava/lang/Object;", 1),
            (
                "getFeature",
                "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/Object;",
                1,
            ),
            ("isSameNode", "(Lorg/w3c/dom/Node;)Z", 1),
            ("isEqualNode", "(Lorg/w3c/dom/Node;)Z", 1),
            (
                "lookupNamespaceURI",
                "(Ljava/lang/String;)Ljava/lang/String;",
                1,
            ),
            ("isDefaultNamespace", "(Ljava/lang/String;)Z", 1),
            ("lookupPrefix", "(Ljava/lang/String;)Ljava/lang/String;", 1),
            ("getTextContent", "()Ljava/lang/String;", 1),
            ("setTextContent", "(Ljava/lang/String;)V", 1),
            ("compareDocumentPosition", "(Lorg/w3c/dom/Node;)S", 1),
            ("getBaseURI", "()Ljava/lang/String;", 1),
        ],
        Attr => &[
            ("getName", "()Ljava/lang/String;", 1),
            ("getSpecified", "()Z", 1),
            ("getValue", "()Ljava/lang/String;", 1),
            ("setValue", "(Ljava/lang/String;)V", 1),
            ("getOwnerElement", "()Lorg/w3c/dom/Element;", 1),
            ("getSchemaTypeInfo", "()Lorg/w3c/dom/TypeInfo;", 1),
            ("isId", "()Z", 1),
            ("getNodeType", "()S", 1),
        ],
        NodeList => &[
            ("item", "(I)Lorg/w3c/dom/Node;", 1),
            ("getLength", "()I", 1),
        ],
        Attributes => &[
            ("getNamedItem", "(Ljava/lang/String;)Lorg/w3c/dom/Node;", 1),
            ("setNamedItem", "(Lorg/w3c/dom/Node;)Lorg/w3c/dom/Node;", 1),
            (
                "removeNamedItem",
                "(Ljava/lang/String;)Lorg/w3c/dom/Node;",
                1,
            ),
            ("item", "(I)Lorg/w3c/dom/Node;", 1),
            ("getLength", "()I", 1),
            (
                "getNamedItemNS",
                "(Ljava/lang/String;Ljava/lang/String;)Lorg/w3c/dom/Node;",
                1,
            ),
            (
                "setNamedItemNS",
                "(Lorg/w3c/dom/Node;)Lorg/w3c/dom/Node;",
                1,
            ),
            (
                "removeNamedItemNS",
                "(Ljava/lang/String;Ljava/lang/String;)Lorg/w3c/dom/Node;",
                1,
            ),
        ],
        WbmpFormat | BmpFormat | GifImageFormat | GifStreamFormat | PngFormat => &[
            ("getInstance", "()Ljavax/imageio/metadata/IIOMetadataFormat;", 9),
            ("canNodeAppear", "(Ljava/lang/String;Ljavax/imageio/ImageTypeSpecifier;)Z", 1),
        ],
        Standard => &[(
            "canNodeAppear",
            "(Ljava/lang/String;Ljavax/imageio/ImageTypeSpecifier;)Z",
            1,
        )],
        ElementSpec | ValueSpec => &[],
    }
}
pub(in crate::wasm::bytecode) fn method_exceptions(
    owner: &str,
    name: &str,
    _desc: &str,
) -> &'static [&'static str] {
    match (owner, name) {
        ("javax/imageio/metadata/IIOMetadata", "mergeTree") => {
            &["javax/imageio/metadata/IIOInvalidTreeException"]
        }
        ("javax/imageio/metadata/IIOMetadata", "setFromTree") => {
            &["javax/imageio/metadata/IIOInvalidTreeException"]
        }
        ("javax/imageio/metadata/IIOMetadataNode", "getNamespaceURI") => {
            &["org/w3c/dom/DOMException"]
        }
        ("javax/imageio/metadata/IIOMetadataNode", "setAttributeNode") => {
            &["org/w3c/dom/DOMException"]
        }
        ("javax/imageio/metadata/IIOMetadataNode", "setIdAttribute") => {
            &["org/w3c/dom/DOMException"]
        }
        ("javax/imageio/metadata/IIOMetadataNode", "setIdAttributeNS") => {
            &["org/w3c/dom/DOMException"]
        }
        ("javax/imageio/metadata/IIOMetadataNode", "setIdAttributeNode") => {
            &["org/w3c/dom/DOMException"]
        }
        ("javax/imageio/metadata/IIOMetadataNode", "getSchemaTypeInfo") => {
            &["org/w3c/dom/DOMException"]
        }
        ("javax/imageio/metadata/IIOMetadataNode", "setUserData") => &["org/w3c/dom/DOMException"],
        ("javax/imageio/metadata/IIOMetadataNode", "getUserData") => &["org/w3c/dom/DOMException"],
        ("javax/imageio/metadata/IIOMetadataNode", "getFeature") => &["org/w3c/dom/DOMException"],
        ("javax/imageio/metadata/IIOMetadataNode", "isSameNode") => &["org/w3c/dom/DOMException"],
        ("javax/imageio/metadata/IIOMetadataNode", "isEqualNode") => &["org/w3c/dom/DOMException"],
        ("javax/imageio/metadata/IIOMetadataNode", "lookupNamespaceURI") => {
            &["org/w3c/dom/DOMException"]
        }
        ("javax/imageio/metadata/IIOMetadataNode", "isDefaultNamespace") => {
            &["org/w3c/dom/DOMException"]
        }
        ("javax/imageio/metadata/IIOMetadataNode", "lookupPrefix") => &["org/w3c/dom/DOMException"],
        ("javax/imageio/metadata/IIOMetadataNode", "getTextContent") => {
            &["org/w3c/dom/DOMException"]
        }
        ("javax/imageio/metadata/IIOMetadataNode", "setTextContent") => {
            &["org/w3c/dom/DOMException"]
        }
        ("javax/imageio/metadata/IIOMetadataNode", "compareDocumentPosition") => {
            &["org/w3c/dom/DOMException"]
        }
        ("javax/imageio/metadata/IIOMetadataNode", "getBaseURI") => &["org/w3c/dom/DOMException"],
        _ => &[],
    }
}
