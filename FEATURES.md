# Feature status

```rockuml tldr
@startmindmap
<style>
mindmapDiagram {
  .ported { BackgroundColor #BBF7D0 }
  .planned { BackgroundColor #FEF3C7 }
  .never { BackgroundColor #E5E7EB }
}
</style>
* rockuml and PlantUML 1.2026.10
** Ported: 30 diagram types <<ported>>
*** Sequence diagrams <<ported>>
*** Class and object diagrams <<ported>>
*** Legacy activity diagrams <<ported>>
*** Use case, component, deployment and ArchiMate diagrams <<ported>>
*** State diagrams <<ported>>
*** Activity diagrams <<ported>>
*** BPM diagrams <<ported>>
*** Wireframes <<ported>>
*** Graphviz sources <<ported>>
*** Network diagrams <<ported>>
*** Mind maps <<ported>>
*** Work breakdown structures <<ported>>
*** Charts <<ported>>
*** Packet diagrams <<ported>>
*** Definitions drawn on their own <<ported>>
*** Creole text <<ported>>
*** Gantt charts <<ported>>
*** Flow diagrams <<ported>>
*** Timing diagrams <<ported>>
*** Wire diagrams <<ported>>
*** JSON data <<ported>>
*** Git diagrams <<ported>>
*** File trees <<ported>>
*** Boards <<ported>>
*** YAML data <<ported>>
*** HCL data <<ported>>
*** EBNF diagrams <<ported>>
*** Regular expression diagrams <<ported>>
*** Entity relationship diagrams <<ported>>
*** Reference cards <<ported>>
left side
** Planned <<planned>>
*** Ditaa diagrams <<planned>>
*** Math <<planned>>
*** LaTeX math <<planned>>
** Not planned <<never>>
*** PlantUML's donors <<never>>
*** Crash reports <<never>>
*** Easter eggs <<never>>
@endmindmap
```

This page compares rockuml with PlantUML 1.2026.10, feature by feature: what is ported and ready to use, what is planned and what is not, with the reason. It is generated from PlantUML's own sources and from rockuml's, so it stays true as both evolve, and when PlantUML publishes a new release, comparing the two releases shows exactly what rockuml has to catch up on.

| Status | Meaning |
|---|---|
| ✅ Ported | Works like in PlantUML. |
| 🟡 Partly ported | Works, except for the parts listed. |
| 🔜 Planned soon | Next on the plan, or a gap in something already ported. |
| 🗓️ Planned later | Planned, after the more widely used features. |
| ⛔ Not planned | Not planned, for the reason given. |

## At a glance

| Area | rockuml |
|---|---|
| Diagram types | 41 of 48 ported, 3 planned, 4 not planned |
| Commands of the ported diagrams | 1162 of 1162 ported |
| Preprocessor functions | 74 of 74 ported |
| Command line flags | 49 of 95 ported |
| Output formats | 6 of 30 ported |
| Style names and properties | 188 of 188 known |

## Diagram types

| Diagram | Status | Reference diagrams | Notes | In PlantUML |
|---|---|---|---|---|
| [The welcome screen of an empty diagram](https://h3ll5ur7er.github.io/rockuml/docs/reference-cards) | ✅ Ported | 30 of 30 match PlantUML |  | `PSystemWelcomeFactory` |
| [The colour chart (`colors`)](https://h3ll5ur7er.github.io/rockuml/docs/reference-cards) | ✅ Ported | 30 of 30 match PlantUML |  | `PSystemColorsFactory` |
| [Sequence diagrams](https://h3ll5ur7er.github.io/rockuml/docs/sequence) | ✅ Ported | 100 of 100 match PlantUML |  | `SequenceDiagramFactory` |
| [Class and object diagrams](https://h3ll5ur7er.github.io/rockuml/docs/class) | ✅ Ported | 97 of 97 match PlantUML |  | `ClassDiagramFactory` |
| [Legacy activity diagrams (`(*) --> "Action"`)](https://h3ll5ur7er.github.io/rockuml/docs/activity) | ✅ Ported | 26 of 26 match PlantUML | Inner activities (`-->{` … `}`) are drawn as PlantUML draws them without Graphviz: as a group framed like a package and titled with its generated name (`##4`, which creole reads as a numbered list). Only Graphviz layouts draw them as one action (`GroupMakerActivity`, `InnerActivity`). | `ActivityDiagramFactory` |
| [Use case, component, deployment and ArchiMate diagrams](https://h3ll5ur7er.github.io/rockuml/docs/component) | ✅ Ported | 86 of 86 match PlantUML |  | `DescriptionDiagramFactory` |
| [State diagrams](https://h3ll5ur7er.github.io/rockuml/docs/state) | ✅ Ported | 39 of 39 match PlantUML |  | `StateDiagramFactory` |
| [Activity diagrams](https://h3ll5ur7er.github.io/rockuml/docs/activity) | ✅ Ported | 111 of 111 match PlantUML |  | `ActivityDiagramFactory3` |
| [BPM diagrams](https://h3ll5ur7er.github.io/rockuml/docs/bpm) | ✅ Ported | 15 of 15 match PlantUML |  | `BpmDiagramFactory` |
| [The license diagram (`license`)](https://h3ll5ur7er.github.io/rockuml/docs/reference-cards) | ✅ Ported |  | Tells rockuml's license (LGPL, with the EPL for its layout code and the licenses of the fonts and content it embeds) in the layout of PlantUML's. | `PSystemLicenseFactory` |
| [The version diagram (`version`)](https://h3ll5ur7er.github.io/rockuml/docs/reference-cards) | ✅ Ported | 30 of 30 match PlantUML | `version`, `authors` and `testdot` tell rockuml's version, license and layout engine instead of PlantUML's, Java's and Graphviz's; `stdlib` lists the embedded libraries as PlantUML does. The license key lines (`keygen`, `keyimport`, `keycheck`, `keydistributor`) are recognised and not planned: PlantUML draws cards for them that request, import or check a key for its professional edition, which rockuml has no use for. | `PSystemVersionFactory` |
| [The skin parameter list (`skinparameters`)](https://h3ll5ur7er.github.io/rockuml/docs/reference-cards) | ✅ Ported | 30 of 30 match PlantUML |  | `PSystemSkinparameterListFactory` |
| [The font list (`listfonts`)](https://h3ll5ur7er.github.io/rockuml/docs/reference-cards) | ✅ Ported |  | Lists the fonts rockuml draws with, its embedded Liberation fonts and the fonts registered with `--font` or `ROCKUML_FONTS`, instead of the machine's: rockuml never picks up system fonts. | `PSystemListFontsFactory` |
| [The emoji list (`emoji`)](https://h3ll5ur7er.github.io/rockuml/docs/reference-cards) | ✅ Ported | 30 of 30 match PlantUML | The browser build has no emoji but the two that file trees draw, so it lists no more. | `PSystemListEmojiFactory` |
| [An Open Iconic icon on its own (`openiconic`)](https://h3ll5ur7er.github.io/rockuml/docs/reference-cards) | ✅ Ported | 30 of 30 match PlantUML | An unknown icon, on which PlantUML crashes, is reported as not ported. | `PSystemOpenIconicFactory` |
| [The Open Iconic list (`listopeniconic`)](https://h3ll5ur7er.github.io/rockuml/docs/reference-cards) | ✅ Ported | 30 of 30 match PlantUML |  | `PSystemListOpenIconicFactory` |
| [The ArchiMate sprite list](https://h3ll5ur7er.github.io/rockuml/docs/reference-cards) | ✅ Ported | 30 of 30 match PlantUML |  | `PSystemListArchimateSpritesFactory` |
| [Wireframes (Salt)](https://h3ll5ur7er.github.io/rockuml/docs/salt) | ✅ Ported | 15 of 15 match PlantUML | `salt` inside `@startuml` and `{{ … }}` embedded diagrams are not ported yet. | `PSystemSaltFactory` |
| [Graphviz sources (`@startdot`)](https://h3ll5ur7er.github.io/rockuml/docs/dot) | ✅ Ported | 11 of 11 match PlantUML | Runs the installed Graphviz `dot`, as PlantUML does, so the command line draws it and the browser build reports it as not available. `-f debug` and `svg-deterministic` always report the crash PlantUML usually reports for them. SVG needs the `INSECURE` or `INTERNET_WITH_DOTSVG` security profile, as in PlantUML. | `PSystemDotFactory` |
| [Network diagrams (nwdiag)](https://h3ll5ur7er.github.io/rockuml/docs/network) | ✅ Ported | 13 of 13 match PlantUML |  | `NwDiagramFactory` |
| [Mind maps](https://h3ll5ur7er.github.io/rockuml/docs/mindmap) | ✅ Ported | 22 of 22 match PlantUML |  | `MindMapDiagramFactory` |
| [Work breakdown structures](https://h3ll5ur7er.github.io/rockuml/docs/wbs) | ✅ Ported | 19 of 19 match PlantUML | The ASCII-art output is not ported (txt formats are planned later). | `WBSDiagramFactory` |
| [Charts](https://h3ll5ur7er.github.io/rockuml/docs/chart) | ✅ Ported | 32 of 32 match PlantUML |  | `ChartDiagramFactory` |
| [Packet diagrams](https://h3ll5ur7er.github.io/rockuml/docs/packet) | ✅ Ported | 12 of 12 match PlantUML |  | `PacketDiagramFactory` |
| [Definitions drawn on their own (`@startdef`)](https://h3ll5ur7er.github.io/rockuml/docs/reference-cards) | ✅ Ported | 30 of 30 match PlantUML |  | `PSystemDefinitionFactory` |
| [The sprite list (`listsprites`)](https://h3ll5ur7er.github.io/rockuml/docs/reference-cards) | ✅ Ported | 30 of 30 match PlantUML |  | `ListSpriteDiagramFactory` |
| [Creole text (`@startcreole`)](https://h3ll5ur7er.github.io/rockuml/docs/creole) | ✅ Ported | 17 of 17 match PlantUML |  | `PSystemCreoleFactory` |
| [Gantt charts](https://h3ll5ur7er.github.io/rockuml/docs/gantt) | ✅ Ported | 24 of 24 match PlantUML | Working hours are not ported yet; `today` without a date is today in UTC. | `GanttDiagramFactory` |
| [Flow diagrams](https://h3ll5ur7er.github.io/rockuml/docs/flow) | ✅ Ported | 8 of 11 match PlantUML | PlantUML keeps the boxes in a `HashMap` keyed by identity hash codes, so the order it draws them in, and where boxes it moves east to make room end up when one lands on another, change with the Java machine; rockuml takes them in the order they were declared. | `FlowDiagramFactory` |
| [Timing diagrams](https://h3ll5ur7er.github.io/rockuml/docs/timing) | ✅ Ported | 32 of 32 match PlantUML | Dates print in UTC; `use date format` knows the common SimpleDateFormat letters. | `TimingDiagramFactory` |
| [Help diagrams (`help keywords`, …)](https://h3ll5ur7er.github.io/rockuml/docs/reference-cards) | ✅ Ported | 30 of 30 match PlantUML | `help fonts` lists the fonts rockuml draws with, as `listfonts` does, not those of the machine. | `HelpFactory` |
| [Wire diagrams](https://h3ll5ur7er.github.io/rockuml/docs/wire) | ✅ Ported | 11 of 11 match PlantUML |  | `WireDiagramFactory` |
| [JSON data](https://h3ll5ur7er.github.io/rockuml/docs/json) | ✅ Ported | 10 of 10 match PlantUML |  | `JsonDiagramFactory` |
| [Git diagrams](https://h3ll5ur7er.github.io/rockuml/docs/git) | ✅ Ported | 12 of 12 match PlantUML |  | `GitDiagramFactory` |
| [File trees](https://h3ll5ur7er.github.io/rockuml/docs/files) | ✅ Ported | 10 of 10 match PlantUML |  | `FilesDiagramFactory` |
| [Boards](https://h3ll5ur7er.github.io/rockuml/docs/board) | ✅ Ported | 10 of 10 match PlantUML |  | `BoardDiagramFactory` |
| [YAML data](https://h3ll5ur7er.github.io/rockuml/docs/yaml) | ✅ Ported | 9 of 9 match PlantUML |  | `YamlDiagramFactory` |
| [HCL data](https://h3ll5ur7er.github.io/rockuml/docs/hcl) | ✅ Ported | 13 of 13 match PlantUML |  | `HclDiagramFactory` |
| [EBNF diagrams](https://h3ll5ur7er.github.io/rockuml/docs/ebnf) | ✅ Ported | 19 of 19 match PlantUML |  | `PSystemEbnfFactory` |
| [Regular expression diagrams](https://h3ll5ur7er.github.io/rockuml/docs/regex) | ✅ Ported | 22 of 22 match PlantUML |  | `PSystemRegexFactory` |
| [Entity relationship diagrams (Chen)](https://h3ll5ur7er.github.io/rockuml/docs/chen) | ✅ Ported | 6 of 6 match PlantUML |  | `ChenEerDiagramFactory` |
| Ditaa diagrams | 🗓️ Planned later |  | On hold: a port of the vendored ditaa code, about 10 000 lines, whose bitmaps can only be compared by pixels. | `PSystemDitaaFactory` |
| Math (`@startmath`) | 🗓️ Planned later |  | On hold: needs a TeX math layout engine. PlantUML's, JLaTeXMath, is under the GPL and left out of the LGPL edition rockuml ports. | `PSystemMathFactory` |
| LaTeX math (`@startlatex`) | 🗓️ Planned later |  | On hold: needs a TeX math layout engine. PlantUML's, JLaTeXMath, is under the GPL and left out of the LGPL edition rockuml ports. | `PSystemLatexFactory` |
| PlantUML's donors | ⛔ Not planned |  | About PlantUML itself, not about diagrams. | `PSystemDonorsFactory` |
| Easter egg | ⛔ Not planned |  | Easter eggs are PlantUML's own. | `PSystemPathFactory` |
| Easter egg | ⛔ Not planned |  | Easter eggs are PlantUML's own. | `PSystemDedicationFactory` |
| Crash reports (`@startcrash`) | ⛔ Not planned |  | PlantUML's way of testing its crash report; rockuml reports crashes on the command line. | `CrashDiagramFactory` |

Reference diagrams are the cases of rockuml's test corpus; a matching one gives the same shapes, at the same coordinates, as PlantUML.

## Commands not yet ported

Every command of a ported diagram type that is not listed here is ported. Commands are named after PlantUML's Java classes.

None.

## Preprocessor functions

All 74 are ported.

## Command line flags

49 of 95 ported. Not ported:

| Name | Status | Notes |
|---|---|---|
| `--gui` | ⛔ Not planned | Belongs to PlantUML's Java runtime or GUI, which rockuml does not have. |
| `--dark-mode` | ⛔ Not planned | Belongs to PlantUML's Java runtime or GUI, which rockuml does not have. |
| `--verbose` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--progress-bar` | ⛔ Not planned | Belongs to PlantUML's Java runtime or GUI, which rockuml does not have. |
| `--splash-screen` | ⛔ Not planned | Belongs to PlantUML's Java runtime or GUI, which rockuml does not have. |
| `--check-graphviz` | ⛔ Not planned | Belongs to PlantUML's Java runtime or GUI, which rockuml does not have. |
| `-pipemap` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--list-keywords` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--ftp-server` | ⛔ Not planned | Belongs to PlantUML's Java runtime or GUI, which rockuml does not have. |
| `--clipboard` | ⛔ Not planned | Belongs to PlantUML's Java runtime or GUI, which rockuml does not have. |
| `--clipboardloop` | ⛔ Not planned | Belongs to PlantUML's Java runtime or GUI, which rockuml does not have. |
| `-debugsvek` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `-printfonts` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `-stdlib` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `-stdrpt` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `-syntax` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `-word` | ⛔ Not planned | Belongs to PlantUML's Java runtime or GUI, which rockuml does not have. |
| `-useseparatorminus` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--eps` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--teps:text` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--html` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--latex` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--latex-nopreamble` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--obfuscate` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--pdf` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--scxml` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--svg-vega` | ⛔ Not planned | Belongs to PlantUML's Java runtime or GUI, which rockuml does not have. |
| `--pdf-vega` | ⛔ Not planned | Belongs to PlantUML's Java runtime or GUI, which rockuml does not have. |
| `--decimal` | ⛔ Not planned | Belongs to PlantUML's Java runtime or GUI, which rockuml does not have. |
| `--txt` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--utxt` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--vdx` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--xmi` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--xmi:argo` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--xmi:custom` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--xmi:script` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--xmi:star` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--base64` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--braille` | 🗓️ Planned later | Recognised and refused with a message; ported on demand. |
| `--enable-stats` | ⛔ Not planned | Belongs to PlantUML's Java runtime or GUI, which rockuml does not have. |
| `--export-stats-html` | ⛔ Not planned | Belongs to PlantUML's Java runtime or GUI, which rockuml does not have. |
| `--export-stats` | ⛔ Not planned | Belongs to PlantUML's Java runtime or GUI, which rockuml does not have. |
| `--html-stats` | ⛔ Not planned | Belongs to PlantUML's Java runtime or GUI, which rockuml does not have. |
| `--xml-stats` | ⛔ Not planned | Belongs to PlantUML's Java runtime or GUI, which rockuml does not have. |
| `--realtime-stats` | ⛔ Not planned | Belongs to PlantUML's Java runtime or GUI, which rockuml does not have. |
| `--loop-stats` | ⛔ Not planned | Belongs to PlantUML's Java runtime or GUI, which rockuml does not have. |

## Output formats

| Format | Status | Notes |
|---|---|---|
| `DEBUG` | ✅ Ported |  |
| `NULL` | ✅ Ported |  |
| `PREPROC` | ✅ Ported |  |
| `PNG` | ✅ Ported |  |
| `SVG_DETERMINISTIC` | ✅ Ported |  |
| `SVG` | ✅ Ported |  |
| `PDF` | 🔜 Planned soon | Next on the plan (Tier 2), through svg2pdf. |
| `EPS` | 🗓️ Planned later | Tier 3 of the plan, ported on demand. |
| `EPS_TEXT` | 🗓️ Planned later | Tier 3 of the plan, ported on demand. |
| `ATXT` | 🗓️ Planned later | Tier 3 of the plan, ported on demand. |
| `UTXT` | 🗓️ Planned later | Tier 3 of the plan, ported on demand. |
| `XMI_STANDARD` | 🗓️ Planned later | Tier 3 of the plan, ported on demand. |
| `XMI_STAR` | 🗓️ Planned later | Tier 3 of the plan, ported on demand. |
| `XMI_ARGO` | 🗓️ Planned later | Tier 3 of the plan, ported on demand. |
| `XMI_CUSTOM` | 🗓️ Planned later | Tier 3 of the plan, ported on demand. |
| `XMI_SCRIPT` | 🗓️ Planned later | Tier 3 of the plan, ported on demand. |
| `SCXML` | 🗓️ Planned later | Tier 3 of the plan, ported on demand. |
| `GRAPHML` | 🗓️ Planned later | Tier 3 of the plan, ported on demand. |
| `PDF_DETERMINISTIC` | 🗓️ Planned later | Tier 3 of the plan, ported on demand. |
| `HTML` | 🗓️ Planned later | Tier 3 of the plan, ported on demand. |
| `LATEX` | 🗓️ Planned later | Tier 3 of the plan, ported on demand. |
| `LATEX_NO_PREAMBLE` | 🗓️ Planned later | Tier 3 of the plan, ported on demand. |
| `LATEX_DETERMINISTIC` | 🗓️ Planned later | Tier 3 of the plan, ported on demand. |
| `BASE64` | 🗓️ Planned later | Tier 3 of the plan, ported on demand. |
| `OBFUSCATE` | 🗓️ Planned later | Tier 3 of the plan, ported on demand. |
| `PNG_EMPTY` | 🗓️ Planned later | Tier 3 of the plan, ported on demand. |
| `RAW` | 🗓️ Planned later | Tier 3 of the plan, ported on demand. |
| `HTML5` | ⛔ Not planned | PlantUML's HTML5 canvas output; SVG covers browsers. |
| `VDX` | ⛔ Not planned | Visio's old XML format. |
| `BRAILLE_PNG` | ⛔ Not planned | Dropped in the plan; may be reconsidered on request. |

## Style names and properties

rockuml knows all 158 style names (the selectors of `<style>` sheets) and all 30 style properties of PlantUML.

## When PlantUML releases a new version

1. Make an inventory of the new release from its sources: `python tools/features/inventory.py <sources> <version> features/plantuml-<version>.json`.
2. Compare it with this one: `python tools/features/compare.py features/plantuml-1.2026.10.json features/plantuml-<version>.json`. The report lists the new, removed and changed diagram types, commands, functions, flags, formats and style names, and says which of the changed ones rockuml has ported, since those need a second look.
3. Port what is new, record decisions for the rest in `features/decisions.json`, set its `inventory` to the new file, and run `python tools/features/status.py` to update this page.
