---
source: https://github.com/sbosio/rla-es
date: 2026-12-08
---
# RLA-ES (Recursos Lingüísticos Abiertos del Español): Spanish Hunspell dictionaries, as also shipped in LibreOffice

Sources read on 2026-12-08: rla-es README.md and LICENSE.md (GitHub API); https://github.com/LibreOffice/dictionaries/tree/master/es (file list, README_hunspell_es.txt, description.xml).

## Status
- rla-es: last push 2026-10-11; latest GitHub release v2.9 (2025-01-02); v2.8 (2023-08-21). GitHub license detection: NOASSERTION (multi-license).
- LibreOffice/dictionaries `es/description.xml`: `<version value="2.9" />`, `<identifier value="spanish.es.dicts.from.rla-es"/>`. Repo last push 2026-11-27.
- LibreOffice `es/` includes per-locale files, e.g. es_ES.aff (169,202 bytes) + es_ES.dic (715,989 bytes), es_MX.aff + es_MX.dic, es_AR, es_CO, etc.

## Scope (README, Spanish original; translated summary)
The project builds spell-check dictionaries "utilizados por aplicaciones de gran difusión como LibreOffice, Apache OpenOffice y Mozilla Firefox" for all major CLDR Spanish variants, including es_ES (España), es_MX (México), es_US and a general `es` (español internacional). README: "el grado de cobertura de cada variante regional puede estar más o menos completa."

## License (LICENSE.md, Spanish original, verbatim)
> El proyecto y los diccionarios se distribuyen bajo un triple esquema de licencias disjuntas: GNU GPL versión 3 o posterior, GNU LGPL versión 3 o posterior o MPL versión 1.1 o posterior. Puede seleccionar libremente bajo cuál de estas licencias realizará el uso.

Translation: the project and dictionaries are distributed under three disjoint licenses (GPL-3.0-or-later, LGPL-3.0-or-later, or MPL-1.1-or-later), at the user's choice. The thesaurus is LGPL-2.1.

LibreOffice README_hunspell_es.txt (verbatim): "se distribuye bajo un triple esquema de licencias disjuntas: GNU GPL versión 3 o posterior, GNU LGPL versión 3 o posterior, ó MPL versión 1.1 o posterior."
