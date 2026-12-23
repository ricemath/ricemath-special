package com.ricemath.special;

import java.nio.file.Files;
import java.nio.file.Path;
import javax.xml.XMLConstants;
import javax.xml.parsers.DocumentBuilderFactory;

/** Offline checks of the Maven Central metadata. */
public final class PackagingTest {
    private PackagingTest() {}

    /** Check the POM against the crate version.
     * @param args unused
     * @throws Exception if metadata is missing or malformed
     */
    public static void main(String[] args) throws Exception {
        var factory = DocumentBuilderFactory.newInstance();
        factory.setFeature(XMLConstants.FEATURE_SECURE_PROCESSING, true);
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_DTD, "");
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_SCHEMA, "");
        var root = factory.newDocumentBuilder().parse("java/pom.xml").getDocumentElement();
        for (String field : new String[] {"groupId", "artifactId", "version", "name", "description", "url",
                "licenses", "developers", "scm"}) {
            if (root.getElementsByTagName(field).getLength() == 0
                    || root.getElementsByTagName(field).item(0).getTextContent().isBlank()) {
                throw new AssertionError("Missing Maven field: " + field);
            }
        }
        String version = root.getElementsByTagName("version").item(0).getTextContent();
        if (!Files.readString(Path.of("Cargo.toml")).contains("\nversion = \"" + version + "\"\n")) {
            throw new AssertionError("Maven version differs from Cargo.toml");
        }
        if (!root.getElementsByTagName("groupId").item(0).getTextContent().equals("com.ricemath")
                || !root.getElementsByTagName("artifactId").item(0).getTextContent().equals("ricemath-special")
                || root.getElementsByTagName("license").getLength() != 2
                || root.getElementsByTagName("dependency").getLength() != 0) {
            throw new AssertionError("Maven coordinates, licenses or dependencies");
        }
        String text = Files.readString(Path.of("java/pom.xml"));
        for (String required : new String[] {"MIT", "Apache-2.0", "maven-source-plugin", "maven-javadoc-plugin"}) {
            if (!text.contains(required)) throw new AssertionError("Missing " + required);
        }
        System.out.println("Maven metadata: coordinates, Central fields, licenses, source/javadoc jars and Cargo version");
    }
}
