# CUANTOR

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · **Deutsch** · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

> Ein Quantencomputer-Simulator für Ihren Desktop: 5 bis 1000 Qubits, mit einer Oberfläche im Stil von IBM Quantum Composer.

**Es ist ein Schein-Quantencomputer in Ihrem Computer: exakte Mathematik, aber keine echte Quantenhardware.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — in einem Atemzug:** CUANTOR ist ein Spielzeug-Quantencomputer auf Ihrem Bildschirm. Sie klicken auf farbige Blöcke, drücken Run und sehen die Antwort. Er ist nur gespielt, nicht der echte.

## Was er kann

- Ein Zeichenbrett wie der Composer von IBM: Wählen Sie farbige Blöcke (Gatter), legen Sie sie auf Linien (Qubits) und sehen Sie zu, wie Balken und eine Kugel zeigen, was passiert. Ein Textfeld schreibt denselben Schaltkreis live in OpenQASM und Qiskit.
- Drei Rechner im Inneren: einer, der sich jede Zahl merkt (bis zu 28 Qubits), einer, der für einfache Gatter superschnell ist (bis zu 4096 Qubits), und einer für Schaltkreise mit nur wenigen Verzweigungen.
- Er kann mitten im Lauf entscheiden (Messen, Reset, If). Sie können eigene Gatter erfinden, vorgetäuschte Fehler (Rauschen) hinzufügen und jedes Ergebnis mit einem Seed wiederholen.
- Er liest OpenQASM-2.0- und -3.0-Dateien und speichert OpenQASM 3.0 oder Qiskit.
- Er spricht mit IBM Quantum: Öffnen Sie Ihren Schaltkreis in IBM Composer oder senden Sie ihn mit dem Schlüssel Ihres eigenen Kontos an eine echte IBM-Maschine.
- Er spricht 8 Sprachen: Rumänisch, Englisch, Französisch, Deutsch, Spanisch, Italienisch, Portugiesisch, Ungarisch.
- Er läuft unter Windows, macOS und Linux. Innen steckt ein einziges Rust-Projekt mit vier Teilen: Kern, Fenster, Befehlszeile und IBM-Anbindung.

> **ELI5 — in einem Atemzug:** Farbige Blöcke, drei Rechner, 8 Sprachen, läuft auf jedem Computer.

## Physikalische Grenzen

Jedes zusätzliche Qubit verdoppelt die Arbeit, wie ein Heft, in dem jedes neue Qubit die Seitenzahl verdoppelt. 24 Qubits brauchen etwa 256 MiB, 28 Qubits etwa 4 GiB. Danach funktionieren nur noch einfache Muster. Eine Gruppe von 1000 Qubits, die sich alle einig sind (GHZ), läuft sofort; ein zufälliger Schaltkreis mit 1000 Qubits ist für jeden normalen Computer unmöglich.

> **ELI5 — in einem Atemzug:** Mehr Qubits bedeuten viel mehr Arbeit. Einfache Muster können riesig sein; unordentliche nicht.

## Schnellstart

Am einfachsten: Laden Sie das Programm herunter (siehe Download) und doppelklicken Sie auf cuantor-gui. Um es selbst mit einer aktuellen Rust-Toolchain zu bauen:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — in einem Atemzug:** Herunterladen, cuantor-gui doppelklicken, spielen.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: Drücken Sie in CUANTOR „Open in IBM Composer“. Eine .qasm-Datei wird gespeichert. Wählen Sie im Composer von IBM File → Upload .qasm file.
- Eine echte Maschine: Tragen Sie Ihren IBM-Schlüssel, die Instanz (CRN) und den Maschinennamen in IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN und IBM_QUANTUM_BACKEND ein (oder in ~/.config/cuantor/ibm.json) und führen Sie dann `cuantor ibm run circuit.qasm --backend NAME` aus. Der Schlüssel verlässt Ihren Computer nie, außer um zu IBM zu gelangen.

> Ehrlicher Hinweis: Dieser Teil wurde noch nicht an einer echten IBM-Maschine ausprobiert, nur an einem Schein-Server und gegen den eingebauten Simulator. Kleine Korrekturen können nötig sein. Schaltkreise mit Reset oder If können nicht gesendet werden.

> **ELI5 — in einem Atemzug:** Sie können Ihren Schaltkreis an die IBM-Website oder an eine echte IBM-Maschine senden. Die echte Maschine haben wir noch nicht ausprobiert.

## Qualität und Audit

Vor Version 0.2.1 haben wir mit aller Kraft versucht, das Programm kaputtzumachen: 59 automatische Tests, zufällige Unsinnseingaben, Schaltkreise, die den gesamten Speicher auffressen sollen, unmögliche Winkel, die drei Rechner gegeneinander geprüft und gefälschte IBM-Antworten, die lügen. Wir haben 7 Fehler gefunden und behoben (siehe Änderungsprotokoll).

> **ELI5 — in einem Atemzug:** Wir haben mit aller Kraft versucht, es kaputtzumachen, 7 Fehler gefunden und behoben.

[Änderungsprotokoll](CHANGELOG.md)

## Download

Programme für Windows, macOS (Apple-Chip und Intel) und Linux sind jeder Version beigefügt. Wählen Sie unten Ihres aus.

**[Neueste Version](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Benutzerhandbuch (PDF)

Erklärt, als wären Sie 10, mit einer winzigen Zusammenfassung für Fünfjährige nach jedem Kapitel. Dasselbe Handbuch in 8 Sprachen.

**[Handbuch herunterladen (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Alle Sprachen: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — in einem Atemzug:** Wählen Sie Ihren Computer, laden Sie herunter, fertig. Das Handbuch ist ein PDF.

## Lizenz

Es wurde noch keine Lizenz festgelegt (Entscheidung des Autors).

---
Gebaut mit Claude. Nur Simulation: Es wird kein Quantenvorteil behauptet.
