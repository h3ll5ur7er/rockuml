#!/usr/bin/env bash
# Builds the golden-model jar from the PlantUML reference sources.
#
# The LGPL source drop references TeaVM and Ant, neither of which ships with it.
# Compile-only stubs (tools/oracle/stubs) stand in for them: TeaVM code is unreachable
# on a JVM, and Ant is outside the oracle's scope.
#
# The jar starts through a small launcher (tools/oracle/launcher) that turns off the minute-dependent
# donation banners of error images, which would make goldens depend on when they were generated.
#
# Graphviz's bundled Windows dot.exe is deliberately left out of the jar so that
# PlantUML falls back to Smetana, the layout engine rockuml ports.
#
# The theme and the library rockuml leaves out for their license (THIRD-PARTY.md) are left out here too, so that
# the lists of themes and libraries stay comparable.
#
# tools/oracle/smetana-trace/hooks.patch adds calls to a layout tracer (SmetanaTrace) to copies of a few
# Smetana sources; reference/ itself stays untouched. The tracer is inert unless ROCKUML_SMETANA_TRACE is set.
# tools/oracle/fixes.patch fixes the regressions of 1.2026.10 that rockuml does not copy, the same way.
set -euo pipefail

source "$(dirname "$0")/common.sh"

reference_sources="$repo_root/reference/plantuml-lgpl-1.2026.10-sources"
stubs="$oracle_dir/stubs"
smetana_trace="$oracle_dir/smetana-trace"
build="$oracle_dir/build"
patched_sources="$build/patched-sources"

[[ -d "$reference_sources" ]] || die "reference sources not found at $reference_sources"

rm -rf "$build/classes" "$patched_sources"
mkdir -p "$build/classes" "$patched_sources"

patches=("$smetana_trace/hooks.patch" "$oracle_dir/fixes.patch")
sed -n 's|^+++ b/||p' "${patches[@]}" | sort -u > "$build/patched.txt"
while read -r source; do
	mkdir -p "$patched_sources/$(dirname "$source")"
	cp "$reference_sources/$source" "$patched_sources/$source"
done < "$build/patched.txt"
for patch_file in "${patches[@]}"; do
	patch --quiet -p1 -d "$patched_sources" < "$patch_file" || die "$(basename "$patch_file") does not apply"
done

find "$reference_sources" -name '*.java' \
	| grep -v -E '/plantuml/ant/' \
	| grep -v -x -F -f <(sed "s|^|$reference_sources/|" "$build/patched.txt") \
	| to_native_paths > "$build/sources.txt"
find "$patched_sources" -name '*.java' | to_native_paths >> "$build/sources.txt"
find "$stubs" "$oracle_dir/launcher" "$smetana_trace" -name '*.java' | to_native_paths > "$build/stubs.txt"

echo "Compiling $(wc -l < "$build/sources.txt") reference sources..."
"$jdk_bin/javac" -nowarn -encoding UTF-8 -d "$build/classes" "@$build/sources.txt" "@$build/stubs.txt" \
	> "$build/javac.log" 2>&1 \
	|| { cat "$build/javac.log"; die "javac failed"; }

echo "Copying resources..."
(cd "$reference_sources" \
	&& find . -type f ! -name '*.java' ! -path './META-INF/*' ! -name 'graphviz.dat' \
	| tar cf - -T - ) | (cd "$build/classes" && tar xf -)
rm -r "$build/classes/themes/puml-theme-sunlust.puml" "$build/classes/stdlib/adaml"
cp "$repo_root/crates/rockuml/assets/stdlib/home.spm" "$build/classes/stdlib/home.spm"

printf 'Main-Class: rockuml.oracle.OracleMain\n' > "$build/manifest.txt"
"$jdk_bin/jar" cfm "$reference_jar" "$build/manifest.txt" -C "$build/classes" .
echo "Built $reference_jar"
