# Fonts

The renderer embeds subsetted TrueType fonts so the generated SVG is portable.

| File                              | Role                                    | Source                         |
| --------------------------------- | --------------------------------------- | ------------------------------ |
| `LibreCaslonText-Regular.ttf`     | authors, meta information, lyrics, page numbers | Libre Caslon Text Regular |
| `LibreCaslonText-Bold.ttf`        | tonic solfa, titles, key labels, jumps  | Libre Caslon Text Bold         |
| `LibreCaslonText-Italic.ttf`      | tempo labels, Fine, Coda, To Coda marks | Libre Caslon Text Italic       |
| `LibreCaslonText-BoldItalic.ttf`  | dynamics                                | Libre Caslon Text Bold Italic  |
| `NotoSansSymbols-Bold.ttf`        | flat/sharp/natural glyph fallback       | Noto Sans Symbols Bold (scaled 1.25×) |

Lyrics use the regular Libre Caslon Text face.

## Licenses

- **Libre Caslon Text** and **Libre Caslon Display**: SIL Open Font License 1.1.
  See `LibreCaslon-OFL.txt`.
- **Noto Sans Symbols**: SIL Open Font License 1.1, copyright The Noto Project
  Authors. See `Noto-OFL.txt`.

## Subsetting

The embedded fonts are generated from the upstream font sources by
`subset.py`:

```sh
python3 -m pip install 'fonttools==4.63.0'
python3 voxalfa-svg/fonts/subset.py
```

The checked-in files were generated with fonttools 4.63.0.
