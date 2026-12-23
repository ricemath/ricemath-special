#!/usr/bin/env bash
# Build a jar offline with JDK tools; run from the repository root.
set -euo pipefail
out=target/java
mkdir -p "$out/main" "$out/tests" "$out/resources" "$out/javadoc"
javac --release 22 -Xlint:all -Werror -d "$out/main" java/src/main/java/com/ricemath/special/*.java
javac --release 22 -Xlint:all -Werror -cp "$out/main" -d "$out/tests" java/src/test/java/com/ricemath/special/*.java
javadoc --release 22 -Xdoclint:all -Werror -quiet -d "$out/javadoc" -sourcepath java/src/main/java com.ricemath.special
separator=:
if [[ "${OS:-}" == Windows_NT ]]; then separator=';'; fi
java -cp "$out/main${separator}$out/tests" com.ricemath.special.PackagingTest
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml)
cp LICENSE-MIT LICENSE-APACHE NOTICE "$out/resources/"
jar --create --file "$out/ricemath-special-$version.jar" -C "$out/main" . -C "$out/resources" .
jar --create --file "$out/ricemath-special-$version-sources.jar" -C java/src/main/java .
jar --create --file "$out/ricemath-special-$version-javadoc.jar" -C "$out/javadoc" .
