# CUANTOR

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · **Latina**

> Simulator computatri quantici pro mensa tua: a 5 usque ad 1000 qubits, cum interfacie in stilo IBM Quantum Composer.

**Computatrum quantum simulatum est intra computatrum tuum: mathematica exacta, sed non verum instrumentum quanticum.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — uno spiritu:** CUANTOR est computatrum quantum lusorium in tabula tua. Lateres coloratos premis, Run premis, et responsum vides. Simulatum est, non verum.

## Quid faciat

- Tabula pingendi qualis est Composer IBM: lateres coloratos (portas) eligis, in lineis (qubits) ponis, et vides quomodo columnae et pila ostendant quid fiat. Tabula textualis eundem circuitum in OpenQASM et Qiskit scribit, in vivo.
- Tres calculatores intus: unus qui omnem numerum meminit (usque ad 28 qubits), unus celerrimus pro portis simplicibus (usque ad 4096 qubits), et unus pro circuitibus paucis tantum ramis.
- Medio cursu decernere potest (measure, reset, if). Portas proprias excogitare, errores simulatos (strepitum) addere, et quemlibet eventum cum seed iterare potes.
- Fasciculos OpenQASM 2.0 et 3.0 legit et in OpenQASM 3.0 vel Qiskit servat.
- Cum IBM Quantum communicat: circuitum tuum in IBM Composer aperi, vel ad machinam veram IBM mitte cum clave rationis tuae.
- Octo linguis loquitur: Romanice, Anglice, Gallice, Germanice, Hispanice, Italice, Lusitanice, Hungarice.
- In Windows, macOS et Linux currit. Intus est unum inceptum Rust quattuor partium: nucleus, fenestra, linea mandatorum et nexus IBM.

> **ELI5 — uno spiritu:** Lateres colorati, tres calculatores, 8 linguae, in omni computatro operatur.

## Fines physici

Omnis qubit additus laborem duplicat, sicut codex in quo omnis qubit novus paginas duplicat. 24 qubits circiter 256 MiB requirunt, 28 qubits circiter 4 GiB. Post hoc solae formae simplices operantur. Coetus 1000 qubits qui omnes consentiunt (GHZ) statim currit; circuitus fortuitus 1000 qubits cuilibet computatro communi impossibilis est.

> **ELI5 — uno spiritu:** Plures qubits multo plus laboris significant. Formae simplices ingentes esse possunt; confusae non possunt.

## Initium celere

Facillimum: programma deprome (vide Depromptio) et bis preme cuantor-gui. Ut ipse id aedifices cum instrumentis Rust recentibus:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — uno spiritu:** Deprome, bis preme cuantor-gui, lude.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: in CUANTOR preme “Open in IBM Composer”. Fasciculus .qasm servatur. In Composer IBM elige File → Upload .qasm file.
- Machina vera: claim IBM tuam, instance (CRN) et nomen machinae pone in IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN et IBM_QUANTUM_BACKEND (vel in ~/.config/cuantor/ibm.json), deinde `cuantor ibm run circuit.qasm --backend NAME` curre. Clavis numquam e computatro tuo exit nisi ut ad IBM eat.

> Monitum sincerum: haec pars nondum in machina vera IBM temptata est, sed tantum in servitore simulato et contra simulatorem insitum. Fortasse parvae correctiones necessariae sunt. Circuitus cum reset vel if mitti non possunt.

> **ELI5 — uno spiritu:** Circuitum tuum ad paginam IBM vel ad machinam veram IBM mittere potes. Machinam veram nondum temptavimus.

## Qualitas et recognitio

Ante versionem 0.2.1 summa ope programma frangere conati sumus: 59 probationes automaticae, quisquiliae fortuitae pro initu, circuitus ad totam memoriam consumendam facti, anguli impossibiles, tres calculatores inter se comparati, et responsa IBM falsa quae mentiuntur. 7 errores invenimus et correximus (vide changelog).

> **ELI5 — uno spiritu:** Summa ope frangere conati sumus, 7 errores invenimus et correximus.

[Changelog](CHANGELOG.md)

## Depromptio

Programmata pro Windows, macOS (assula Apple et Intel) et Linux ad omnem editionem adiuncta sunt. Tuum infra elige.

**[Editio recentissima](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Manuale usoris (PDF)

Explicatum quasi decem annos natus sis, cum parvo summario pro quinquenni post omne caput. Idem manuale in 8 linguis.

**[Manuale deprome (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Omnes linguae: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — uno spiritu:** Computatrum tuum elige, deprome, factum est. Manuale est PDF.

## Licentia

Nulla licentia nondum constituta est (electio auctoris).

---
Aedificatum cum Claude. Simulatio tantum: nulla praestantia quantica asseritur.
