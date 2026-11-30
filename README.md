# Rusty Pomodoro Overlay

Ein persönlicher Pomodoro-Timer für **Windows 11**. Ein kleines, randloses Overlay zeigt die Restzeit der aktuellen Phase. Das Tray-Icon bietet dasselbe Menü wie ein Rechtsklick aufs Overlay.

## Installieren

Alle Dateien hängen am [neuesten Release](https://github.com/ckroeger/rusty-pomodoro-overlay/releases/latest). Es gibt drei Wege:

1. **Installer (empfohlen):** `rusty-pomodoro-overlay-setup.exe` ausführen. Er braucht keine Adminrechte und installiert nach `%LOCALAPPDATA%\Programs\Rusty Pomodoro Overlay\`. Er legt einen Eintrag im Startmenü an, auf Wunsch auch *Mit Windows starten*. Ein Update ist dasselbe Setup in neuerer Version.
2. **Nur die Exe (portabel):** `rusty-pomodoro-overlay.exe` herunterladen und von einem beliebigen Ordner aus starten.
3. **Aus dem Quelltext:** siehe *Bauen*. Das legt `%USERPROFILE%\.cargo\bin\rusty-pomodoro-overlay.exe` an.

**Nichts ist signiert.** Beim ersten Start warnt Windows SmartScreen: „Weitere Informationen“ → „Trotzdem ausführen“. Ob der Download unverändert ist, zeigt der Vergleich mit `SHA256SUMS.txt` vom Release:

```powershell
Get-FileHash .\rusty-pomodoro-overlay-setup.exe   # Hash muss in SHA256SUMS.txt stehen (dort klein geschrieben)
```

Hält ein Virenscanner die Exe nach dem Download oder beim Update kurz fest, meldet Windows, die Datei werde „von einem anderen Prozess verwendet“. Dann ein paar Sekunden warten und erneut versuchen.

Gestartet wird über das Startmenü, die Exe direkt oder *Mit Windows starten*. Ein zweiter Start öffnet keine zweite Instanz, er holt das laufende Overlay hervor.

**Deinstallieren** über *Einstellungen → Apps → Installierte Apps* (*Apps & Features*). Das entfernt Programmordner, Startmenü-Eintrag und *Mit Windows starten*. Der Datenordner `%USERPROFILE%\.rusty_pomodoro_overlay\` mit Einstellungen und Themes bleibt stehen. Wer ihn nicht mehr braucht, löscht ihn von Hand.

## Bauen

Voraussetzung ist Rust ab 1.92 mit dem Ziel `x86_64-pc-windows-msvc` und das Windows SDK (bei den Visual Studio Build Tools mit „Desktopentwicklung mit C++“ dabei). Ohne SDK bricht der Build ab, weil `build.rs` App-Icon und Versionsinfo einbettet.

```
cargo install --path .
```

Den Installer baut [Inno Setup 6](https://jrsoftware.org/isinfo.php) nach `cargo build --release`:

```
iscc /DAppVersion=1.4.0 installer\rusty-pomodoro-overlay.iss
```

Das Ergebnis liegt unter `target\release\rusty-pomodoro-overlay-setup.exe`.

## Beenden

**Beenden** geht nur über *Beenden* im Menü (Rechtsklick aufs Overlay oder Klick aufs Tray-Icon). Alt+F4 auf dem Overlay bewirkt absichtlich nichts.

## Bedienung

- **Linksklick** aufs Overlay: Starten, Anhalten, Fortsetzen. Mit dem Fokus im Overlay geht das auch mit der **Leertaste**.
- **Ziehen** verschiebt das Overlay, **`Strg`+Mausrad** ändert die Größe (50 % bis 300 %).
- **Rechtsklick**, `Umschalt+F10` oder die Menütaste öffnen das Menü. Das Tray-Icon öffnet dasselbe Menü mit Links- und Rechtsklick.
- Ist *Click-through* an, gehen Klicks durchs Overlay. Ausschalten geht dann nur noch über das Tray-Icon.

## Einstellungen

Alle Einstellungen stehen in

```
%USERPROFILE%\.rusty_pomodoro_overlay\einstellungen.toml
```

Beim ersten Start legt die App die Datei mit Kommentaren an. Änderungen im Editor wirken innerhalb von etwa einer Sekunde. Ungültige Werte ersetzt die App durch die Voreinstellung und meldet das oben im Menü. Wer neu anfangen will, löscht die Datei. Das Fenster *Einstellungen …* im Menü ändert dieselbe Datei.

## Eigene Themes

Eigene Themes sind TOML-Dateien im Theme-Ordner:

```
%USERPROFILE%\.rusty_pomodoro_overlay\themes\
```

*Theme-Ordner öffnen* im Menü legt ihn an und öffnet ihn. Fehlende Felder übernimmt ein Theme von *Dunkel*.

Fehlt der Theme-Ordner beim Start, legt die App ihn an und schreibt das Beispiel-Theme *Tomate* hinein (`tomate.toml` und das Muster `tomate.png`). Aktiv bleibt *Dunkel*. *Tomate* ist ein gewöhnliches eigenes Theme: änderbar, und gelöscht bleibt es weg. Wer schon einen Theme-Ordner hat, benennt ihn um oder löscht ihn, um *Tomate* zu bekommen. Kurzfassung von `tomate.toml` (die Datei selbst ist kommentiert):

```toml
name = "Tomate"
schrift = "jetbrains_mono"
fokus = "#F2553A"
kurze_pause = "#8BD45B"
lange_pause = "#E8C547"
hintergrund = "#13221AD9"
vordergrund = "#EAF5E4"
gedaempft = "#3F5A47"
bild = "tomate.png"
tray_zeichen = "🍅"
```

- Farben als `"#RRGGBB"` oder `"#RRGGBBAA"`. Der Alphakanal von `hintergrund` ist die Deckkraft des Overlays und gilt auch für ein Bild.
- `schrift`: `"ubuntu"` (Voreinstellung), `"inter"` oder `"jetbrains_mono"`.
- `bild`: JPG oder PNG, relativ zur Theme-Datei. Es füllt das Overlay und wird mittig beschnitten.
- `tray_zeichen`: genau ein Unicode-Zeichen, einfarbig in der Farbe der Phase. Lässt es sich nicht darstellen (z. B. 👍🏽 oder 👨‍💻), zeigt das Tray-Icon einen Kreis.

### Theme-Editor

Im Einstellungsfenster unter *Aussehen* lassen sich alle Felder des aktiven eigenen Themes ändern: Name, Schrift, Farben, Deckkraft, Bild und Tray-Zeichen. Das Overlay zeigt jede Änderung sofort. In die Datei schreibt die App etwa eine Sekunde nach der letzten Änderung, beim Schließen des Fensters und beim Beenden. Kommentare in der Datei bleiben dabei erhalten.

- *Dunkel* und *Hell* sind nicht änderbar. **Als eigenes Theme kopieren** legt eine Kopie im Theme-Ordner an und macht sie zum aktiven Theme. Das geht mit jedem Theme. Der Dateiname kommt aus dem Namen („Meine Tomate!“ → `meine-tomate.toml`).
- *Bild wählen …* kopiert das Bild in den Theme-Ordner. Gibt es dort schon eine andere Datei mit demselben Namen, wird hochgezählt (`foto-2.jpg`). ✕ entfernt nur den Eintrag, die Bilddatei bleibt liegen.
- Ein ungültiger Wert in der Datei steht mit ⚠ neben dem Feld. Eine Änderung im Editor ersetzt ihn.
- Gelöscht wird ein Theme im Explorer.

## iGPU bevorzugen

Auf Laptops mit zwei Grafikkarten (z. B. Intel + NVIDIA) muss die App auf der **integrierten Grafik** laufen, sonst ist der Hintergrund des Overlays **nicht durchsichtig**, sondern deckend. Auf der dedizierten Grafikkarte geht der Alphakanal verloren; das ist eine Grenze von OpenGL auf solchen Laptops. Nebenbei braucht die App auf der integrierten Grafik deutlich weniger Arbeitsspeicher (gemessen etwa 94 MB statt 168 MB).

Das erledigt die App selbst: Kennt Windows für den Pfad der Exe noch keine Wahl, trägt sie beim Start *Energiesparmodus* ein, denselben Wert wie Einstellungen → Grafik. Eine dort schon getroffene Wahl bleibt unangetastet. Der Eintrag hängt am Pfad der Exe, Installer, portable Exe und `cargo run` bekommen also je einen eigenen. Der Deinstaller entfernt den Eintrag der installierten Exe.

Ändern lässt sich die Wahl so:

1. Einstellungen → System → Anzeige → Grafik
2. die Exe auswählen, nach dem Installer `%LOCALAPPDATA%\Programs\Rusty Pomodoro Overlay\rusty-pomodoro-overlay.exe`, aus dem Quelltext `%USERPROFILE%\.cargo\bin\rusty-pomodoro-overlay.exe`
3. *Energiesparmodus* oder *Hohe Leistung* wählen

Welche Grafikkarte läuft, zeigt die Zeile *Grafik* im Einstellungsfenster.

## Autostart

*Mit Windows starten* im Einstellungsfenster trägt den Pfad der **gerade laufenden** Exe ein. Also in der installierten Version einschalten, nicht aus `cargo run` heraus. Sonst zeigt der Eintrag auf `target\…`. Der Installer kann denselben Eintrag setzen, der Deinstaller entfernt ihn immer.

## Grenzen

- Auf der dedizierten Grafikkarte eines Laptops mit zwei Grafikkarten ist der Hintergrund deckend (siehe *iGPU bevorzugen*).
- Der Modus *Bitte nicht stören* von Windows 11 wird nicht erkannt. Nur bei Vollbild-Anwendungen und Präsentationen spielt die App keinen Ton.
- Der Timer-Stand wird nicht gespeichert. Nach einem Neustart beginnt Fokusphase 1.

## Lizenzen

Die Schriften *Inter* und *JetBrains Mono* stehen unter der SIL Open Font License 1.1 (`assets/OFL-Inter.txt`, `assets/OFL-JetBrainsMono.txt`). In *Inter* sind die gleich breiten Ziffern (`tnum`) fest eingebaut.
