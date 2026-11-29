# Rusty Pomodoro Overlay

Ein persönlicher Pomodoro-Timer für Windows, der die Restzeit der aktuellen Phase in einem kleinen, randlosen Fenster über dem Desktop anzeigt.

## Sprache

**Overlay**:
Das kleine, randlose Fenster ohne Titelleiste, das Restzeit und aktuelle Phase zeigt; die einzige ständig sichtbare Oberfläche der App.
_Vermeiden_: Widget, Popup, Hauptfenster

**Einstellungsfenster**:
Das normale Fenster mit Titelleiste, das man bei Bedarf über das Menü öffnet, um Dauern, Zyklus, automatischen Start, Hinweise und Theme einzustellen.
_Vermeiden_: Optionen, Dialog

**Einstellungsdatei**:
Die Textdatei, die alle Einstellungen enthält, auch die, die man über Menü oder Maus ändert; sie lässt sich von Hand bearbeiten.
_Vermeiden_: Config, Konfigurationsdatei

**Immer-im-Vordergrund**:
Ein an- und abschaltbarer Modus, in dem das Overlay über allen anderen Fenstern liegt; ausgeschaltet verhält es sich wie ein normales randloses Fenster.
_Vermeiden_: Always-on-top-Fenster, Pin-Modus

**Ausgeblendet**:
Das Overlay ist nicht sichtbar, die App und der Ablauf laufen weiter; erreichbar bleibt sie über das Tray-Icon.
_Vermeiden_: minimiert, versteckt

**Click-through**:
Ein an- und abschaltbarer Modus, in dem Mausklicks durch das Overlay hindurch beim Fenster darunter ankommen; das Overlay selbst ist dann mit der Maus nicht erreichbar.
_Vermeiden_: Durchklicken, Ghost-Modus

**Phase**:
Ein zeitlich begrenzter Abschnitt des Pomodoro-Ablaufs; entweder Fokusphase, kurze Pause oder lange Pause.
_Vermeiden_: Session, Intervall, Runde

**Fokusphase**:
Die Phase konzentrierten Arbeitens (klassisch 25 Minuten).
_Vermeiden_: Pomodoro (als Phasenname), Arbeitsphase, Sprint

**Theme**:
Ein benannter Satz visueller Einstellungen für das Overlay: Akzentfarbe je Phase, Hintergrund mit Deckkraft, Vordergrund- und gedämpfte Farbe, eine von drei eingebauten Schriften, optional ein Hintergrundbild und ein Tray-Zeichen. Layout und Größe gehören nicht dazu.
_Vermeiden_: Skin, Stil

**Eingebautes Theme**:
Ein in die App eingebautes, nicht änderbares Theme (*Dunkel*, *Hell*).

**Eigenes Theme**:
Ein Theme als Datei im Theme-Ordner; was es nicht festlegt, übernimmt es von *Dunkel*.
_Vermeiden_: Custom-Theme, Benutzer-Theme

**Beispiel-Theme**:
Das eigene Theme *Tomate*, das die App beim Anlegen des Theme-Ordners mitliefert; danach ändert und löscht man es wie jedes eigene Theme.
_Vermeiden_: Demo-Theme, Standard-Theme

**Akzentfarbe**:
Die Farbe, an der man die aktuelle Phase erkennt; jedes Theme hat eine je Phase.

**Tray-Icon**:
Das Symbol der laufenden App im Infobereich der Taskleiste; es zeigt die aktuelle Phase in ihrer Akzentfarbe und folgt dem Theme.
_Vermeiden_: App-Icon, Taskleistensymbol

**App-Icon**:
Das feste Symbol der App selbst, das Windows für Programmdatei, Verknüpfung, Installer und Einstellungsfenster zeigt; es hängt weder von Phase noch Theme ab.
_Vermeiden_: Tray-Icon, Logo (außer auf der Webseite)

**Läuft**:
Zustand der aktuellen Phase, in dem ihre Restzeit abläuft.

**Angehalten**:
Zustand der aktuellen Phase, in dem ihre Restzeit stillsteht und erhalten bleibt; man kommt durch *Anhalten* hinein und durch *Fortsetzen* wieder heraus.
_Vermeiden_: pausiert, Pausieren (kollidiert mit der Phase *Pause*)

**Bereit**:
Zustand, in dem die nächste Phase feststeht, aber noch nicht gestartet wurde; von ihr ist noch keine Zeit verstrichen.
_Vermeiden_: wartend, gestoppt

**Zyklus**:
Die Folge von Fokusphasen mit kurzen Pausen dazwischen, die mit der langen Pause endet; danach beginnt ein neuer Zyklus.
_Vermeiden_: Runde, Satz, Session

**Zyklus-Fortschritt**:
Die wievielte Fokusphase des aktuellen Zyklus gerade dran ist (z. B. 2 von 4).
_Vermeiden_: Zähler

**Überzeit**:
Die Zeit, die seit dem Ablauf einer Phase vergangen ist, während die nächste Phase bereit ist und noch nicht gestartet wurde; sie wird nur angezeigt und wirkt nicht auf den Ablauf.
_Vermeiden_: Nachlauf, Verzug

**Überspringen**:
Die aktuelle Phase sofort beenden und zur nächsten übergehen; eine übersprungene Fokusphase zählt für den Zyklus-Fortschritt wie eine abgelaufene.

**Hinweis**:
Die Meldung, dass die Restzeit einer Phase abgelaufen ist, per Ton, Aufblinken des Overlays und Tray-Icon; vom Nutzer selbst ausgelöste Wechsel (Überspringen, Starten, Zurücksetzen) erzeugen keinen.
_Vermeiden_: Benachrichtigung, Alarm, Wecker

**Primäraktion**:
Die je nach Zustand passende Hauptaktion: aus *bereit* Starten, aus *läuft* Anhalten, aus *angehalten* Fortsetzen.

**Phase zurücksetzen**:
Die aktuelle Phase erhält wieder ihre volle Dauer und ist bereit; der Zyklus-Fortschritt bleibt.

**Neu beginnen**:
Den aktuellen Zyklus verwerfen und einen neuen mit der ersten Fokusphase im Zustand bereit beginnen.
_Vermeiden_: Reset (mehrdeutig)
