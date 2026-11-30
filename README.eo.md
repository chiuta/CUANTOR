# CUANTOR

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · **Esperanto** · [Latina](README.la.md)

> Simulilo de kvantuma komputilo por via labortablo: de 5 ĝis 1000 kubitoj, kun interfaco laŭ la stilo de IBM Quantum Composer.

**Ĝi estas ŝajniga kvantuma komputilo en via komputilo: preciza matematiko, sed ne vera kvantuma aparataro.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — per unu spiro:** CUANTOR estas ludila kvantuma komputilo sur via ekrano. Vi alklakas kolorajn blokojn, premas Run kaj vidas la respondon. Ĝi estas ŝajniga, ne la vera.

## Kion ĝi faras

- Desegna tabulo kiel la Composer de IBM: vi elektas kolorajn blokojn (pordojn), metas ilin sur liniojn (kubitojn) kaj rigardas kiel stangoj kaj pilko montras kio okazas. Teksta panelo skribas la saman cirkviton en OpenQASM kaj Qiskit, viva.
- Tri kalkuliloj interne: unu kiu memoras ĉiun nombron (ĝis 28 kubitoj), unu superrapida por simplaj pordoj (ĝis 4096 kubitoj) kaj unu por cirkvitoj kun nur kelkaj branĉoj.
- Ĝi povas decidi meze de ekzekuto (measure, reset, if). Vi povas elpensi proprajn pordojn, aldoni ŝajnigajn erarojn (bruon) kaj ripeti ajnan rezulton per seed.
- Ĝi legas dosierojn de OpenQASM 2.0 kaj 3.0 kaj konservas en OpenQASM 3.0 aŭ Qiskit.
- Ĝi komunikas kun IBM Quantum: malfermu vian cirkviton en IBM Composer, aŭ sendu ĝin al vera maŝino de IBM per via propra konta ŝlosilo.
- Ĝi parolas 8 lingvojn: rumane, angle, france, germane, hispane, itale, portugale, hungare.
- Ĝi funkcias en Windows, macOS kaj Linukso. Interne estas unu Rust-projekto kun kvar partoj: kerno, fenestro, komandlinio kaj ligo kun IBM.

> **ELI5 — per unu spiro:** Koloraj blokoj, tri kalkuliloj, 8 lingvoj, funkcias en ĉiu komputilo.

## Fizikaj limoj

Ĉiu kroma kubito duobligas la laboron, kiel kajero en kiu ĉiu nova kubito duobligas la paĝojn. 24 kubitoj bezonas ĉirkaŭ 256 MiB, 28 kubitoj ĉirkaŭ 4 GiB. Poste funkcias nur simplaj ŝablonoj. Grupo de 1000 kubitoj kiuj ĉiuj konsentas (GHZ) funkcias tuj; hazarda cirkvito kun 1000 kubitoj estas neebla por ajna ordinara komputilo.

> **ELI5 — per unu spiro:** Pli da kubitoj signifas multe pli da laboro. Simplaj ŝablonoj povas esti grandegaj; malordaj ne.

## Rapida komenco

Plej facile: elŝutu la programon (vidu Elŝuto) kaj duoble alklaku cuantor-gui. Por mem konstrui ĝin per aktuala ilaro de Rust:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — per unu spiro:** Elŝutu, duoble alklaku cuantor-gui, ludu.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: en CUANTOR premu „Open in IBM Composer“. Ĝi konservas dosieron .qasm. En la Composer de IBM elektu File → Upload .qasm file.
- Vera maŝino: metu vian ŝlosilon de IBM, instance (CRN) kaj la nomon de la maŝino en IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN kaj IBM_QUANTUM_BACKEND (aŭ en ~/.config/cuantor/ibm.json), poste rulu `cuantor ibm run circuit.qasm --backend NAME`. La ŝlosilo neniam forlasas vian komputilon, krom por iri al IBM.

> Honesta averto: ĉi tiu parto ankoraŭ ne estis provita sur vera maŝino de IBM, nur sur ŝajniga servilo kaj kontraŭ la enkonstruita simulilo. Eble necesas etaj korektoj. Cirkvitoj kun reset aŭ if ne povas esti senditaj.

> **ELI5 — per unu spiro:** Vi povas sendi vian cirkviton al la retejo de IBM aŭ al vera maŝino de IBM. La veran maŝinon ni ankoraŭ ne provis.

## Kvalito kaj revizio

Antaŭ la versio 0.2.1 ni forte klopodis rompi la programon: 59 aŭtomataj testoj, hazarda rubo kiel enigo, cirkvitoj faritaj por manĝi la tutan memoron, neeblaj anguloj, la tri kalkuliloj kontrolitaj unu kontraŭ la alia kaj falsaj respondoj de IBM kiuj mensogas. Ni trovis kaj riparis 7 erarojn (vidu la changelog).

> **ELI5 — per unu spiro:** Ni forte klopodis rompi ĝin, trovis 7 erarojn kaj riparis ilin.

[Changelog](CHANGELOG.md)

## Elŝuto

Programoj por Windows, macOS (peceto de Apple kaj Intel) kaj Linukso estas almetitaj al ĉiu eldono. Elektu la vian sube.

**[Plej nova eldono](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Uzantomanlibro (PDF)

Klarigita kvazaŭ vi estus 10-jara, kun eta resumo por 5-jarulo post ĉiu ĉapitro. La sama gvidilo en 8 lingvoj.

**[Elŝutu la gvidilon (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Ĉiuj lingvoj: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — per unu spiro:** Elektu vian komputilon, elŝutu, finite. La gvidilo estas PDF.

## Licenco

Ankoraŭ neniu licenco estas difinita (elekto de la aŭtoro).

---
Konstruita per Claude. Nur simulado: neniu kvantuma avantaĝo estas asertata.
