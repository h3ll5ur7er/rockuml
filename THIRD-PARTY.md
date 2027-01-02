# Third-party content

rockuml's binaries and wasm module embed the content below, as PlantUML's distribution does. Each part
remains under the license of its authors.

Two parts of PlantUML's distribution are left out because they are under the GPL: the theme `sunlust` and the
standard library `adaml`.

## Fonts

The Liberation Sans, Serif and Mono fonts, Copyright (c) 2012 Red Hat, Inc., with digitized data
Copyright (c) 2010 Google Corporation, are licensed under the SIL Open Font License 1.1:
[crates/rockuml/assets/fonts/LICENSE-Liberation.txt](crates/rockuml/assets/fonts/LICENSE-Liberation.txt).

## Emoji

The emoji graphics are [Twemoji](https://github.com/twitter/twemoji), Copyright 2020 Twitter, Inc and
other contributors, licensed under CC-BY 4.0 (https://creativecommons.org/licenses/by/4.0/).

## Open Iconic

The `<&icon>` glyphs are [Open Iconic](https://github.com/iconic/open-iconic), licensed under the MIT
License:

```text
The MIT License (MIT)

Copyright (c) 2014 Waybury

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
```

## ArchiMate sprites

The built-in ArchiMate sprites come from [Archi](https://www.archimatetool.com), by way of PlantUML.

## Themes

The `!theme` themes in [crates/rockuml/assets/themes](crates/rockuml/assets/themes) name their author and
license in their own header, which rockuml keeps:

| Author | Themes | License |
|---|---|---|
| Brett Schwarz ([puml-themes](https://github.com/bschwarz/puml-themes)) | 22 | MIT |
| [Drakemor](https://github.com/Drakemor) | 8 | MIT |
| [future-architect](https://github.com/future-architect) | 3 | Apache License, Version 2.0 |
| KingPlus-lang | 1 | MIT |
| Matthew Leather, Denis Bondarenko, Bharat Rajagopalan, The-Lum | 9 | as distributed with PlantUML |

## Standard library

The `<lib/...>` includes are the libraries of PlantUML's standard library
([plantuml-stdlib](https://github.com/plantuml/plantuml-stdlib)). Each is under the license of its project:

| Library | Version | Project |
|---|---|---|
| `archimate` | 3.2.2 | https://github.com/plantuml-stdlib/Archimate-PlantUML |
| `aws` | 18.02.22 | https://github.com/milo-minderbinder/AWS-PlantUML |
| `awslib` | 14.0.0 | https://github.com/awslabs/aws-icons-for-plantuml |
| `awslib10` | 10.0.0 | https://github.com/awslabs/aws-icons-for-plantuml |
| `awslib14` | 14.0.0 | https://github.com/awslabs/aws-icons-for-plantuml |
| `awslib20` | 20.0 | https://github.com/awslabs/aws-icons-for-plantuml |
| `azure` | 2.2.0 | https://github.com/plantuml-stdlib/Azure-PlantUML |
| `bootstrap` | 1.13.1 | https://github.com/twbs/icons |
| `bootstrap1.12.1` | 1.12.1 | https://github.com/twbs/icons |
| `bootstrap1.13.1` | 1.13.1 | https://github.com/twbs/icons |
| `c4` | 2.13.0 | https://github.com/plantuml-stdlib/C4-PlantUML |
| `classy` | 1.0.2 | https://github.com/james-gadrow-kr/classy-plantuml |
| `classy-c4` | 1.0.3 | https://github.com/james-gadrow-kr/classy-c4 |
| `cloudinsight` | 1.0.0 | https://github.com/plantuml-stdlib/cicon-plantuml-sprites |
| `cloudogu` | 1.0.2 | https://github.com/cloudogu/plantuml-cloudogu-sprites |
| `domainstory` | 0.4.0 | https://github.com/johthor/DomainStory-PlantUML |
| `edgy` | 0.8.0 | https://github.com/boessu/plantuml-stdlib |
| `eip` | 1.0.0 | https://github.com/plantuml-stdlib/EIP-PlantUML |
| `elastic` | 0.0.1 | https://github.com/Crashedmind/PlantUML-Elastic-icons |
| `gcp` | 6.0.0 | https://github.com/Crashedmind/PlantUML-icons-GCP |
| `ibm` | 1.0.1 | https://github.com/XReyRobert/ibm-icons-for-plantuml |
| `k8s` | 1.0.0 | https://github.com/dcasati/kubernetes-PlantUML |
| `kubernetes` | 5.3.45 | https://github.com/plantuml-stdlib/plantuml-kubernetes-sprites |
| `logos` | 1.1.0 | https://github.com/plantuml-stdlib/gilbarbara-plantuml-sprites |
| `material` | 2.1.19 | https://github.com/Templarian/MaterialDesign |
| `material2` | 2.1.19 | https://github.com/Templarian/MaterialDesign |
| `material2.1.19` | 2.1.19 | https://github.com/Templarian/MaterialDesign |
| `material7` | 7.4.47 | https://github.com/Templarian/MaterialDesign-SVG/ |
| `material7.4.47` | 7.4.47 | https://github.com/Templarian/MaterialDesign-SVG/ |
| `office` | 1.0.0 | https://github.com/Roemer/plantuml-office |
| `osa` | 0.0.1 | https://github.com/Crashedmind/PlantUML-opensecurityarchitecture-icons |
| `osa2` | 0.0.1 | https://github.com/Crashedmind/PlantUML-opensecurityarchitecture2-icons |
| `tupadr3` | 3.0.0 | https://github.com/tupadr3/plantuml-icon-font-sprites |

## PlantUML

The default skin, the error-image logo and the packaging of the standard library are part of PlantUML and
share its license (see [NOTICE.md](NOTICE.md)).
