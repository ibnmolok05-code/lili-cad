# Bundled fonts

Both fonts are SIL Open Font License 1.1 (full text beside each font). They are variable fonts,
one file each, so one registration path and real weight instances (no synthesised bold).
Registered at start-up by `cadcraft_fonts::bundled::register()`.

| File | Family | Role | Upstream | sha256 |
| --- | --- | --- | --- | --- |
| Cairo-VF.ttf | Cairo (axes slnt, wght) | default Arabic fallback, sans | github.com/google/fonts, path ofl/cairo/Cairo[slnt,wght].ttf, commit 1bd51da0cd8eb178b9877b3440089fcc4151a983 (2026-12-02) | 667c987182391c91f4e57a2f455b1794fb5e3ee6ca4ef3383e86bb690fa9c964 |
| NotoNaskhArabic-VF.ttf | Noto Naskh Arabic (axis wght) | serif and body Arabic | github.com/google/fonts, path ofl/notonaskharabic/NotoNaskhArabic[wght].ttf, commit ad2e6647e3d97ad5a8b6b5f95042f99161af5915 (2026-04-27) | 67b5a525a661b607971fbd3f96a81b89d3a768e74534fca84f18ac97e6fab72f |

Licence files: Cairo-OFL.txt (a4554e17...62a9), NotoNaskhArabic-OFL.txt (a7a5a25e...e13af).
Check: `sha256sum assets/*.ttf` and compare with the table.
The commit is the latest one touching the font's folder when it was fetched, and the files were
fetched from that exact commit.
