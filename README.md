<div align="center">

# 🐾 Runner Cats

**Ein Rudel. Eine Straße. Viel zu viele Hunde.**

![Trailer: Das Katzenrudel rennt durch sechs Welten](docs/trailer.webp)

![Rust](https://img.shields.io/badge/Rust-2024-orange?logo=rust) ![Welten](https://img.shields.io/badge/Welten-14-ff2f9a) ![Level](https://img.shields.io/badge/Level-70-20e0ff) ![Bosse](https://img.shields.io/badge/Bosse-15-ff4030)

</div>

Crowd Runner in 2,5D-Ansicht von hinten: Dein Katzenrudel rennt und schießt von allein, du lenkst.
Tore lassen das Rudel wachsen, Kisten bringen Waffen und Drohnen, und am Ende jedes Levels wartet ein Hund,
der größer ist als alle davor.

Figuren, Kulissen, Musik und Geräusche entstehen vollständig im Programm. Jede der 14 Welten hat ihre eigene Musik, jeder Boss seine eigene Stimme. Es gibt keine einzige Bild-, Modell- oder Klangdatei.

## Losrennen

**[Fertiges Spiel für Windows herunterladen](https://github.com/mandexelvis/Runner-Cats/releases/latest)**: ZIP entpacken, `runner-cats.exe` starten, fertig.

Oder selbst bauen:

```
git clone https://github.com/mandexelvis/Runner-Cats
cd Runner-Cats
start.cmd
```

`start.cmd` baut bei Bedarf und startet das Spiel unter Windows. Du brauchst dafür nur [Rust](https://rustup.rs).

| Taste | Wirkung |
| --- | --- |
| Maus oder A D / Pfeile | Rudel lenken |
| Leertaste / rechte Maustaste | Katzenminze, wenn die grüne Leiste voll ist |
| Esc | Pause |
| F11 | Vollbild |

## 14 Welten

Jede Welt hat fünf Level, im letzten wartet ihr Boss.

| | |
| :---: | :---: |
| ![Neonstadt](docs/neon.jpg)<br>**Neonstadt** · Boss: Bulldozer Bruno | ![Nebelhafen](docs/harbor.jpg)<br>**Nebelhafen** · Boss: Killerwaldi |
| ![Rummelplatz](docs/fair.jpg)<br>**Rummelplatz** · Boss: Madame Pudel | ![Zwingerfestung](docs/fortress.jpg)<br>**Zwingerfestung** · Boss: Zerberus |
| ![Tropfsteinhöhle](docs/cave.jpg)<br>**Tropfsteinhöhle** · Boss: Grubenhund Gustav | ![In den Wolken](docs/clouds.jpg)<br>**In den Wolken** · Boss: Donnerdogge |
| ![Unter Wasser](docs/sea.jpg)<br>**Unter Wasser** · Boss: Admiral Seehund | ![Weltraumstation](docs/station.jpg)<br>**Weltraumstation** · Boss: Kommandant Sputnik |
| ![Lavaplanet](docs/lava.jpg)<br>**Lavaplanet** · Boss: Magmastiff | ![Idyllische Wiese](docs/meadow.jpg)<br>**Idyllische Wiese** · Boss: Waldi der Endlose |
| ![Weihnachtsmarkt](docs/christmas.jpg)<br>**Weihnachtsmarkt** · Boss: Knecht Wuffrecht | ![Horror-Tierheim](docs/shelter.jpg)<br>**Horror-Tierheim** · Boss: Doktor Maulkorb |
| ![Albtraum](docs/nightmare.jpg)<br>**Albtraum** · Boss: Nachtmops | ![Friedhof](docs/graveyard.jpg)<br>**Friedhof** · Boss: Baron Knochen |

Ab der Höhle tragen die Hunde passende Kopfbedeckung, und dem Rudel rollt etwas entgegen: Felsbrocken, Seeminen,
Schneebälle, Kürbisse oder ein sehr großes Auge.

## Bosse

| | |
| :---: | :---: |
| ![Admiral Seehund](docs/boss_admiral.jpg) | ![Nachtmops](docs/boss_nightmare.jpg) |
| ![Magmastiff](docs/boss_magma.jpg) | ![Baron Knochen](docs/boss_baron.jpg) |

Rote Flächen kündigen den nächsten Einschlag an. Manche Bosse stürmen vor, andere rufen ihre Meute, schicken eine Welle
über alle drei Bahnen, lassen etwas rollen oder werden kurz unverwundbar.

## So funktioniert es

- **Tore:** Blau hilft, Rot schadet, Gold verbessert Waffen. Schüsse fliegen durch jedes Tor hindurch und erhöhen dabei
  die Zahl von Plus- und Minustoren. Dahinter richten sie weniger an, also gut zielen.
- **Schwierigkeit:** Gemütlich, Normal, Schwer oder Krallenhart, jederzeit im Menü umstellbar. Höhere Stufen bringen
  zähere Hunde, schwächere Schüsse hinter Toren und mehr Fische. Der Endlos-Rekord zählt je Stufe.
- **Trotz:** Jede Niederlage im selben Level gibt beim nächsten Versuch etwas mehr Schaden.
- **Waffen:** Wollknäuel-Werfer, Gräten-Gatling, Laserpointer, Thunfisch-Raketen, Fellblitz.
- **Kisten** geben beim Zerschießen ihren Inhalt frei; dagegenlaufen kostet Katzen.
- **Staubsauger, Sägen und Rollendes** lassen sich nicht zerstören, nur umlaufen.
- **Fische** kaufen dauerhafte Ausrüstung und bleiben auch nach Niederlagen erhalten.
- **Endlos:** Welt auf Welt, immer schwerer. Vom 1. Dezember bis 6. Januar beginnt der Lauf auf dem Weihnachtsmarkt.

| | |
| :---: | :---: |
| ![Titelbild](docs/title.jpg) | ![Levelauswahl](docs/levels.jpg) |
| ![Ausrüstung](docs/gear.jpg) | ![Sieg](docs/won.jpg) |

Spielstand und Einstellungen liegen unter `%APPDATA%\RunnerCats`.

## Unter der Haube

Eigener Renderer auf [miniquad](https://github.com/not-fl3/miniquad): Instanzen, Schattenkarte, Spiegelung auf nasser
Straße, HDR mit Überstrahlen und ein gekrümmter Horizont.

| Datei | Inhalt |
| --- | --- |
| `src/track.rs` | Welten, Waffen, Tore und Streckenbau; Gegner richten sich nach der erwarteten Rudelstärke |
| `src/difficulty.rs` | Schwierigkeitsstufen und ihre Regeln |
| `src/sim.rs` | Spielablauf ohne Grafik, dazu der eingebaute Mitspieler |
| `src/gfx.rs`, `src/shaders.rs` | Renderer, Beläge und Himmel |
| `src/models.rs`, `src/outfits.rs` | Katzen, Hunde, Bosse und Kopfbedeckungen |
| `src/scenery.rs`, `src/worlds.rs`, `src/glyphs.rs` | Kulissen und Neonschrift |
| `src/scene.rs`, `src/fx.rs` | Szenenaufbau, Kamera und Effekte |
| `src/play.rs`, `src/main.rs`, `src/ui.rs` | Lauf, Menüs und Anzeigen |
| `src/music.rs`, `src/neon.rs` | Musik: je Welt ein eigenes Stück in drei Spuren (Fläche, Lauf, Boss) |
| `src/synth.rs` | Instrumente, Trommeln, Hall und Tierstimmen |
| `src/audio.rs` | Geräusche und Bossstimmen |
| `src/jukebox.rs` | Lädt und überblendet die Musik im Hintergrund |
| `src/pace.rs` | Passt die Auflösung der Szene an die Grafikkarte an |

### Prüfen

- `sh check.sh` lässt alle Tests laufen. Der eingebaute Mitspieler spielt dabei alle 70 Level auf jeder Stufe durch.
- `runner-cats --shots <Ordner> [Filter]` legt Ansichten als PNG ab, `runner-cats --listen <Ordner>` schreibt alle Musikstücke und Geräusche als WAV, `runner-cats --film <Ordner>` die Einzelbilder des Trailers.
  Beides rührt den Spielstand nicht an.

### Veröffentlichen

Fassung in `Cargo.toml` und Text in `.github/release-notes.md` anpassen, committen, dann den passenden Tag pushen
(`git tag v1.0.0`, `git push origin v1.0.0`). GitHub testet, baut und stellt das Release bereit.

## Code signing policy

Die Programme in den [Releases](https://github.com/mandexelvis/Runner-Cats/releases) sind derzeit **nicht signiert**.
Geplant ist eine Signatur über die [SignPath Foundation](https://signpath.org/), ein Antrag ist noch nicht gestellt.

- **Herkunft:** Jedes Release baut GitHub Actions aus dem Quelltext dieses Repositorys, siehe
  [release.yml](.github/workflows/release.yml).
- **Committers, reviewers and approvers:** [mandexelvis](https://github.com/mandexelvis)
- **Privacy policy:** This program will not transfer any information to other networked systems unless specifically
  requested by the user or the person installing or operating it.
- **Deinstallieren:** Programmordner löschen. Spielstand und Einstellungen liegen unter `%APPDATA%\RunnerCats`.

## Lizenz

Runner Cats steht unter der [MIT-Lizenz](LICENSE): Du darfst es frei nutzen, ändern und weitergeben, solange der
Lizenztext dabeibleibt.

## Fremdes

Die Schrift „Russo One“ steht unter der SIL Open Font License, siehe [assets/OFL-RussoOne.txt](assets/OFL-RussoOne.txt).
Alle Lizenztexte der eingebauten Bibliotheken stehen in [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt) und im Spiel
unter Hilfe, „Lizenzen“. Wer das Spiel weitergibt, legt die Datei neben die EXE. Nach Änderungen an den Abhängigkeiten
erneuert `sh licenses.sh` die Sammlung; `sh check.sh` meldet, wenn sie veraltet ist.
