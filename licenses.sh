#!/bin/sh
# Stellt THIRD-PARTY-LICENSES.txt aus den tatsächlich eingebauten Bibliotheken zusammen.
# Nach jeder Änderung an Cargo.lock aufrufen: sh licenses.sh
# Mit --check wird nur geprüft, ob die Datei noch stimmt.
set -e
cd "$(dirname "$0")"
target=THIRD-PARTY-LICENSES.txt
new=target/licenses.tmp
mkdir -p target
# Quellordner der Bibliotheken, aus dem Pfad von macroquad abgeleitet
registry=$(cargo metadata --format-version 1 --locked | tr '\\' '/' | grep -oE '"[^"]*/macroquad-[0-9.]+/+Cargo.toml"' | head -1 | sed 's/^"//; s#/*macroquad-[^/]*/*Cargo.toml"$##; s#//*#/#g')
rust=$(rustc --print sysroot | tr '\\' '/')/share/doc/rust/licenses

line() { echo "================================================================================"; }
title() { echo; line; echo "$1"; line; echo; }
missing=""

{
    echo "Runner Cats: licenses of third-party software and fonts"
    echo
    echo "This program contains the components listed below. Where a component offers a"
    echo "choice of licenses, the text reproduced here is the one that applies."
    title "Font: Russo One (SIL Open Font License 1.1)"
    cat assets/OFL-RussoOne.txt
    cargo tree --locked --prefix none --format '{p}|{l}' -e normal | sed 's/ (\*)//; s/ (proc-macro)//' | sort -u | grep -v '^runner-cats ' > target/crates.tmp
    while IFS='|' read -r package license; do
        folder="$registry/$(echo "$package" | sed 's/ v/-/')"
        [ -d "$folder" ] || { echo "Quellen fehlen: $folder" >&2; exit 1; }
        title "$package ($license)"
        files=$(cd "$folder" && ls | grep -iE '^(license|licence)(-mit|-unicode)?(\.md|\.txt)?$' || true)
        if [ -n "$files" ]; then
            for f in $files; do cat "$folder/$f"; echo; done
        else
            # Diese Pakete liefern keinen Text mit, nur Lizenzname und Urheber.
            author=$(sed -n 's/^authors = \["\([^"<]*[^"< ]\).*/\1/p' "$folder/Cargo.toml")
            case "$license" in
                *MIT*) echo "Copyright (c) $author"; echo; grep -v '<year>' "$rust/MIT.txt" ;;
                *) echo "Kein Lizenztext: $package" >&2; exit 1 ;;
            esac
        fi
        # Texte zu Code, den eine Bibliothek ihrerseits übernommen hat
        if [ -d "$folder/licenses" ]; then
            find "$folder/licenses" -type f | sort | while read -r f; do echo; echo "--- ${f#"$folder"/}"; echo; cat "$f"; done
        fi
    done < target/crates.tmp
    title "Rust standard library (MIT OR Apache-2.0)"
    echo "Copyright (c) The Rust Project Contributors"
    echo
    grep -v '<year>' "$rust/MIT.txt"
    title "GCC runtime (GPL-3.0-or-later WITH GCC-exception-3.1)"
    echo "Parts of libgcc are linked under the GCC Runtime Library Exception:"
    echo
    cat "$rust/GCC-exception-3.1.txt"
    title "MinGW-w64 runtime"
    cat assets/COPYING.MinGW-w64-runtime.txt
} | tr -d '\r' > "$new"

if [ "$1" = "--check" ]; then
    tr -d '\r' < "$target" | cmp -s - "$new" || { echo "$target ist veraltet, bitte sh licenses.sh aufrufen"; exit 1; }
    echo "$target ist aktuell"
else
    cp "$new" "$target"
    echo "$target: $(wc -l < target/crates.tmp) Bibliotheken"
fi
