# Fonts

Nodalia Design's typefaces, all under the SIL Open Font License 1.1.

| Font | Use | Source | Licence |
| --- | --- | --- | --- |
| Nodalia Arco | Text, controls, titles and numbers | Drawn by Nodalia: `sources/nodalia-arco` in https://github.com/getnodalia/foundation/tree/nodalia/fonts (a1dfea8) | `nodalia-arco/OFL.txt` |
| Nodalia Arco Técnica | The engineering suite | The same sources. In the Rust crate, `packages/egui/crate/fonts/` | its `OFL.txt` |
| Nodalia Arco KR, Arabic and Armenian, with their Mono | Korean, Arabic (Persian and Kurdish too) and Armenian, right behind Arco. `nodalia-arco` and the engineering suite place them | The same sources, [Foundation 0c41421](https://github.com/getnodalia/foundation/commit/0c41421d1a217f16a18f9a32880b49d112cf9420). `nodalia-arco-scripts/` | `nodalia-arco-scripts/OFL.txt` |
| Sora (variable, `wght`) | Splash titles, and apps that have not moved to Arco | https://github.com/google/fonts/tree/main/ofl/sora | `sora/OFL.txt` |
| Inter (variable, `opsz`,`wght`) | Apps that have not moved to Arco, and what follows it where Arco is not installed | https://github.com/google/fonts/tree/main/ofl/inter | `inter/OFL.txt` |

Arco files are copies of the ones in Foundation: change them there, then copy them here. Sora and Inter are the unmodified variable fonts from google/fonts. Reserved font names apply to them: do not rename or modify them.

Pinned to [Foundation 1.250](https://github.com/getnodalia/foundation/commit/230b07dc968cd1d6dcfa50edc93f8310b3ea815a). Engineering values use **Nodalia Arco Mono** 1.310 Regular, from [Foundation 0c41421](https://github.com/getnodalia/foundation/commit/0c41421d1a217f16a18f9a32880b49d112cf9420), SIL OFL 1.1.

The compatibility export retains **IBM Plex Mono** Regular, OFL-1.1, from https://github.com/google/fonts/tree/main/ofl/ibmplexmono (fetched 2026-11-13; SHA-256 `6a3412f058c7d8dfd9170c41e85ade48e5156ecb89356110ca57a0a27734af46`). It lives inside the Rust crate, `packages/egui/crate/fonts/`, so a vendored copy of the crate carries it; see `docs/suites/engineering.md`. Reserved Font Name "Plex": unmodified file only.

Nodalia Emoji 1.0 is in `packages/gtk/crate/fonts/nodalia-emoji`, from [Foundation](https://github.com/getnodalia/foundation/tree/25874e832612e2cb5a8fa92d96455190d1eb6807/fonts), SIL OFL 1.1. Ship its OFL and Unicode notice (`nodalia_arco::UNICODE_NOTICE`). The `color-emoji` feature of `nodalia-arco` draws it in Nodalia UI, behind the text fonts.
