# Runner Cats

Crowd Runner mit Katzen gegen Hunde: Dein Rudel rennt von allein durch düstere Neonstraßen, schießt auf alles vor sich
und wächst durch Tore. 2,5D-Ansicht von hinten, vier Welten, 20 Level, fünf Bosse und ein Endlosmodus.

Eigenständiges Spiel: Figuren, Kulissen, Schrift aus Neonröhren, Musik und Geräusche entstehen im Programm selbst.
Einzige fremde Datei ist die Schrift „Russo One“ (SIL Open Font License, siehe `assets/OFL-RussoOne.txt`).

## Starten

`start.cmd` baut bei Bedarf und startet das Spiel. Voraussetzung ist Rust (`cargo`).

## Steuerung

| Taste | Wirkung |
| --- | --- |
| Maus oder A D / Pfeile | Rudel lenken |
| Leertaste / rechte Maustaste | Katzenminze, wenn die grüne Leiste voll ist |
| Esc | Pause |
| F11 | Vollbild |

## Ablauf

- **Tore:** Blau hilft, Rot schadet, Gold verbessert Waffen. Schüsse auf Zahlentore erhöhen deren Zahl.
- **Waffen:** Wollknäuel-Werfer, Gräten-Gatling, Laserpointer, Thunfisch-Raketen, Fellblitz.
- **Kisten** geben beim Zerschießen ihren Inhalt frei; dagegenlaufen kostet Katzen.
- **Staubsauger und Sägen** lassen sich nicht zerstören, nur umlaufen.
- **Bosse** kündigen Angriffe mit roten Flächen an.
- **Fische** kaufen dauerhafte Ausrüstung und bleiben auch nach Niederlagen erhalten.

Spielstand und Einstellungen liegen unter `%APPDATA%\RunnerCats`.

## Aufbau

| Datei | Inhalt |
| --- | --- |
| `src/track.rs` | Welten, Waffen, Tore und Streckenbau; Gegner richten sich nach der erwarteten Rudelstärke |
| `src/sim.rs` | Spielablauf ohne Grafik, dazu der eingebaute Mitspieler |
| `src/gfx.rs`, `src/shaders.rs` | Renderer: Schatten, Spiegelung, Überstrahlen, gekrümmter Horizont |
| `src/models.rs`, `src/scenery.rs`, `src/glyphs.rs` | Figuren, Kulissen und Neonschrift |
| `src/scene.rs`, `src/fx.rs` | Szenenaufbau, Kamera und Effekte |
| `src/play.rs`, `src/main.rs`, `src/ui.rs` | Lauf, Menüs und Anzeigen |
| `src/audio.rs` | Musik und Geräusche |

## Prüfen

- `sh check.sh` lässt alle Tests laufen. Der eingebaute Mitspieler spielt dabei den ganzen Feldzug durch.
- `runner-cats --shots <Ordner> [Filter]` legt Ansichten als PNG ab, ohne den Spielstand anzufassen.
