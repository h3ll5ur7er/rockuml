# rockuml

[![CI](https://img.shields.io/github/actions/workflow/status/h3ll5ur7er/rockuml/ci.yml?branch=main&label=CI&logo=githubactions&logoColor=white)](https://github.com/h3ll5ur7er/rockuml/actions/workflows/ci.yml)
[![@rockuml/core on npm](https://img.shields.io/npm/v/%40rockuml%2Fcore?label=%40rockuml%2Fcore&logo=npm&color=cb3837)](https://www.npmjs.com/package/@rockuml/core)
[![@rockuml/angular on npm](https://img.shields.io/npm/v/%40rockuml%2Fangular?label=%40rockuml%2Fangular&logo=angular&color=dd0031)](https://www.npmjs.com/package/@rockuml/angular)
[![PlantUML compatibility](https://img.shields.io/badge/PlantUML-1.2026.10-1f6feb?logo=data:image/svg%2bxml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI+PHBhdGggZmlsbD0id2hpdGUiIGQ9Ik0yIDNoOXY2SDJ6TTEzIDE1aDl2NmgtOXpNNiA5aDJ2Nmg1djJINnoiLz48L3N2Zz4=)](FEATURES.md)
[![License: LGPL 3.0 or later](https://img.shields.io/badge/license-LGPL--3.0--or--later-blue)](LICENSE)
[![Documentation](https://img.shields.io/badge/docs-live%20examples-ea580c?logo=readthedocs&logoColor=white)](https://h3ll5ur7er.github.io/rockuml/)

A PlantUML-compatible diagram renderer written in Rust: one self-contained binary for Windows, Linux and macOS
(and a WebAssembly build), with no Java required and no Graphviz except for raw `@startdot` sources.

Compatibility target: **PlantUML 1.2026.10**. See [PLAN.md](PLAN.md) for the porting plan and the definition of
"compatible".

Ready-made binaries for Windows, Linux and macOS, and the web package, are on the repository's releases page:
every change to `main` that passes CI is published as a pre-release.

## Usage

```bash
rockuml diagram.puml                    # writes diagram.png next to it, as PlantUML does
rockuml --svg diagram.puml              # diagram.svg
rockuml --svg -o out "docs/**/*.puml"   # every .puml under docs/, each into an out/ beside it
cat diagram.puml | rockuml --svg -pipe > diagram.svg
rockuml --check-syntax diagrams/        # exit status 200 when a diagram has errors
rockuml -DAUTHOR=John --theme mars diagram.puml
```

rockuml takes PlantUML's command line: the same flags (old spellings such as `-tsvg` included), directories and
wildcards, `-pipe`, defines and config files, `--extract-source` from PNG or SVG metadata, and the same exit
statuses. `rockuml --help` and `rockuml --help-more` list what it supports. Flags for features rockuml does not have
(other output formats such as PDF or ASCII art, the GUI) are refused with a message and status 1,
as are diagrams that need parts of PlantUML not ported yet.

A diagram with several pages (`newpage`) writes one file per page: `diagram.png`, `diagram_001.png`, and so on.
`-f svg-deterministic` writes SVG measured with PlantUML's fixed width table instead of fonts, the same on every
machine.

### As a server for editor plugins

```bash
rockuml --http-server:8080              # or --http-server:8080:127.0.0.1 to listen locally only
```

serves diagrams like PlantUML's built-in server: `GET /svg/<code>` and `/png/<code>` (also under `/plantuml/`),
`POST /render` with `{"source": "...", "options": ["-tsvg"]}`, and `/serverinfo`. Point an editor's PlantUML plugin at
`http://localhost:8080` (in VS Code: `"plantuml.render": "PlantUMLServer"`, `"plantuml.server": "http://localhost:8080"`).
Add `:stop` to let `GET /stopserver` stop it.

### Supported diagrams

- Sequence diagrams (`@startuml`), laid out like PlantUML's teoz engine, the only sequence engine of 1.2026.10.
- Class, object, use case, component, deployment, archimate and state diagrams (`@startuml`) and Chen ER diagrams
  (`@startchen`), laid out by `crates/smetana`, a bit-exact port of PlantUML's Smetana (its Java translation of
  Graphviz `dot`), so no Graphviz installation is needed.
- Activity diagrams in the current syntax (`:action;`, `if`/`switch`/`while`/`repeat`, `fork`/`split`, partitions,
  notes, swimlanes, `goto`/`label`, `detach`/`kill`), laid out like PlantUML's `ftile` engine. The legacy syntax
  (`(*) --> "action"`) is not ported yet.
- Mind maps (`@startmindmap`) and work breakdown structures (`@startwbs`).
- JSON and YAML documents (`@startjson`, `@startyaml`), with `#highlight`.
- File trees (`@startfiles`), with notes.
- Boards (`@startboard`): story maps of activities and their releases.
- Wire diagrams (`@startwire`, undocumented in PlantUML): nested blocks joined by wires and buses.
- Flow diagrams (`@startflow`, undocumented in PlantUML): boxes on a grid, each a step from the one before.
- BPM diagrams (`@startbpm`), which PlantUML has but does not document: events, merges and branches on a grid.
- Charts (`@startchart`): bar, line, area and scatter series, with legends and annotations.
- Git commit graphs (`@startgit`) from `git log --graph` output.
- Graphviz sources (`@startdot`), drawn by an installed Graphviz `dot` as PlantUML does (command line only).
- Network diagrams (`@startnwdiag`): networks, servers, groups and peer links.
- Packet diagrams (`@startpacketdiag`): fields laid out bit by bit under a bit scale.
- Timing diagrams (`@startuml` with `robust`, `concise`, `clock`, `binary`, `analog` and `rectangle` players).
- Gantt charts (`@startgantt`), except working hours.
- Salt wireframes (`@startsalt`) and creole text (`@startcreole`).

Their text takes PlantUML's creole markup, including sprites (`sprite $name …`, `<$name>`, the stdlib and built-in
archimate sprites), images (`<img:file.png>`, data URIs and URLs) and emoji (`<:smile:>`). Images named by a path are
read relative to the diagram file; like PlantUML, rockuml refuses system paths such as `/etc/` unless
`PLANTUML_SECURITY_PROFILE` says otherwise.

For other diagram types rockuml reports that they are not ported yet and exits with status 1; the phases in
[PLAN.md](PLAN.md) say when they come.

[FEATURES.md](FEATURES.md) lists every diagram type, command, preprocessor function, command line flag and output
format of PlantUML, and whether rockuml ports it, plans to, or won't (with the reason). It is generated from both
projects' sources by `tools/features`, which also compares two PlantUML releases to show what a new one asks of
rockuml.

### Fonts

Text is measured with embedded fonts: the Liberation fonts, which have the metrics of Arial, Times New Roman and
Courier New, the fonts PlantUML uses on Windows. Images therefore look the same on every machine and match PlantUML
run on Windows.

To use other fonts, register their files and name them in the diagram as usual (`skinparam defaultFontName`,
`<font:...>`, styles):

```bash
rockuml --font ~/fonts/Inter.ttf --font ~/fonts/more/ diagram.puml
```

`--font` takes a `.ttf`, `.otf` or `.ttc` file, or a directory of them, and can be repeated. The `ROCKUML_FONTS`
environment variable holds more such paths, separated like `PATH`. Fonts are registered under their family names; a
family nobody registered falls back to the default sans-serif font, as in PlantUML.

`-f svg-deterministic` measures text with PlantUML's built-in width table instead of fonts.

## Build and test

```bash
cargo build --release
cargo test
```

`cargo test` includes the parity suite (`crates/rockuml-cli/tests/parity`), which runs rockuml over every case in
`tests/corpus` and compares the output with the golden files that PlantUML produced. Cases listed in
`tests/parity-passing.txt` must keep passing. To record cases that have started passing:

```bash
ROCKUML_PARITY_RECORD=1 cargo test -p rockuml-cli --test parity
```

## Web / wasm

rockuml also runs in the browser, as `rockuml.wasm` with a small JavaScript module, `web/rockuml.js`, and no other
runtime. Build it (needs the `wasm32-unknown-unknown` target: `rustup target add wasm32-unknown-unknown`):

```bash
bash tools/build-wasm.sh          # writes web/rockuml.wasm
```

Try it in the demo page, an editor with a live preview:

```bash
cd web
python -m http.server             # then open http://localhost:8000
```

Use it from your own page or from Node. It is also on npm as `@rockuml/core` (`npm install @rockuml/core`, then
`import { load } from '@rockuml/core'`):

```js
import { load, RockumlError } from './rockuml.js';

const rockuml = await load();     // fetches rockuml.wasm next to rockuml.js; or pass a URL, bytes or a WebAssembly.Module
const { data, pageCount, isError } = await rockuml.render(source, { format: 'svg', page: 0 });
```

`format` is `svg`, `png`, `svg-deterministic`, `debug` or `preproc`; `data` is a string, or a `Uint8Array` for PNG.
`page` counts the pages of all diagrams in the source, in the order the CLI writes their files. `isError` says the
image shows the diagram's errors. Sources without a diagram, pages past the last, and diagram types rockuml has not
ported yet throw a `RockumlError` (with `notPorted` set for the latter). In Node, pass the bytes:
`load(await readFile('web/rockuml.wasm'))`.

The wasm build has no files, URLs or environment variables, so `!include` of files and URLs fails; dates are local
time. To keep the download small it leaves out the standard library (`!include <C4/...>` fails like a library that
does not exist) and the emoji but the two file trees draw: these are the engine's `stdlib` and `emoji` cargo features,
on by default.

Its tests render corpus cases and compare them with the goldens:

```bash
node --test web/rockuml.test.mjs
```

## Website

`site/` holds rockuml's website: documentation for every diagram type, with live examples you can edit, and a
playground. It is an Angular 22 application that renders with the wasm build in the browser; CI deploys it to
GitHub Pages. To work on it, build the wasm module first (see above), then:

```bash
cd site
npm ci
npm start                       # http://localhost:4200
npm test                        # unit tests, and every documentation example rendered with rockuml.wasm
npm run format:check
```

The documentation pages are Markdown files in `site/projects/site/src/app/docs/content/`; a ```` ```rockuml ````
fence is a live example, and each page opens with one marked ```` ```rockuml tldr ````.

`site/projects/rockuml-angular` is the Angular component library the site is built with, published on npm as
`@rockuml/angular`: it renders diagrams (`<rockuml-diagram>`), and `@rockuml/angular/editor` adds a CodeMirror
editor and a live playground.

## Adding corpus cases

Put a `.puml` file under `tests/corpus/<area>/` and generate its goldens with the reference implementation
(see [tools/oracle/README.md](tools/oracle/README.md)):

```bash
bash tools/oracle/generate-goldens.sh tests/corpus/<area>/<case>.puml
```

## License

rockuml is a port of [PlantUML](https://plantuml.com) by Arnaud Roques and, like the PlantUML edition it was
ported from, is distributed under the GNU Lesser General Public License, version 3 or later
([LICENSE](LICENSE), with the GPL it builds on in [COPYING](COPYING)). The layout crate
[crates/smetana](crates/smetana), a port of Graphviz code, is under the Eclipse Public License 1.0.

Using rockuml puts no obligation on what you draw with it: the diagrams belong to their authors. Only
passing rockuml itself on, changed or not, comes with the LGPL's conditions on rockuml's own code.
[NOTICE.md](NOTICE.md) gives the details, and [THIRD-PARTY.md](THIRD-PARTY.md) the fonts, emoji, icons,
themes and libraries rockuml carries.
