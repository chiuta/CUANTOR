# CUANTOR

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · **Čeština** · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

> Simulátor kvantového počítače pro váš stolní počítač: od 5 do 1000 qubitů, s rozhraním ve stylu IBM Quantum Composer.

**Je to předstíraný kvantový počítač uvnitř vašeho počítače: přesná matematika, ale ne skutečný kvantový hardware.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — jedním dechem:** CUANTOR je hračkový kvantový počítač na vaší obrazovce. Klikáte na barevné kostky, stisknete Run a uvidíte odpověď. Je to jen předstírané, ne skutečné.

## Co umí

- Kreslicí plocha jako IBM Composer: vyberete barevné kostky (brány), položíte je na čáry (qubity) a sloupce a kulička ukážou, co se děje. Textový panel zapisuje stejný obvod v OpenQASM a Qiskit, živě.
- Uvnitř jsou tři kalkulačky: jedna, která si pamatuje každé číslo (až 28 qubitů), jedna superrychlá pro jednoduché brány (až 4096 qubitů) a jedna pro obvody jen s několika větvemi.
- Umí se rozhodovat uprostřed běhu (measure, reset, if). Můžete vymýšlet vlastní brány, přidávat předstírané chyby (šum) a zopakovat libovolný výsledek pomocí seedu.
- Čte soubory OpenQASM 2.0 a 3.0 a ukládá do OpenQASM 3.0 nebo Qiskit.
- Komunikuje s IBM Quantum: otevřete svůj obvod v IBM Composeru, nebo ho pošlete na skutečný stroj IBM pomocí vlastního klíče k účtu.
- Mluví 8 jazyky: rumunsky, anglicky, francouzsky, německy, španělsky, italsky, portugalsky, maďarsky.
- Běží na Windows, macOS a Linuxu. Uvnitř je jeden projekt v Rustu o čtyřech částech: jádro, okno, příkazový řádek a spojení s IBM.

> **ELI5 — jedním dechem:** Barevné kostky, tři kalkulačky, 8 jazyků, funguje na každém počítači.

## Fyzikální limity

Každý další qubit zdvojnásobí práci, jako sešit, kde každý nový qubit zdvojnásobí počet stránek. 24 qubitů potřebuje asi 256 MiB, 28 qubitů asi 4 GiB. Pak fungují už jen jednoduché vzory. Skupina 1000 qubitů, které se všechny shodují (GHZ), běží okamžitě; náhodný obvod o 1000 qubitech je pro jakýkoli běžný počítač nemožný.

> **ELI5 — jedním dechem:** Více qubitů znamená mnohem více práce. Jednoduché vzory mohou být obrovské; chaotické ne.

## Rychlý start

Nejjednodušší: stáhněte program (viz Stažení) a dvakrát klikněte na cuantor-gui. Chcete-li ho sestavit sami s aktuální sadou nástrojů Rustu:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — jedním dechem:** Stáhnout, dvakrát kliknout na cuantor-gui, hrát si.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: v CUANTORu stiskněte „Open in IBM Composer“. Uloží se soubor .qasm. V IBM Composeru zvolte File → Upload .qasm file.
- Skutečný stroj: zadejte svůj klíč IBM, instanci (CRN) a název stroje do IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN a IBM_QUANTUM_BACKEND (nebo do ~/.config/cuantor/ibm.json) a pak spusťte `cuantor ibm run circuit.qasm --backend NAME`. Klíč neopustí váš počítač, leda aby šel k IBM.

> Upřímné varování: tato část zatím nebyla vyzkoušena na skutečném stroji IBM, jen na předstíraném serveru a proti vestavěnému simulátoru. Mohou být potřeba drobné opravy. Obvody s reset nebo if nelze odeslat.

> **ELI5 — jedním dechem:** Svůj obvod můžete poslat na web IBM nebo na skutečný stroj IBM. Skutečný stroj jsme zatím nevyzkoušeli.

## Kvalita a audit

Před verzí 0.2.1 jsme se program snažili usilovně rozbít: 59 automatických testů, náhodný nesmyslný vstup, obvody vytvořené tak, aby sežraly veškerou paměť, nemožné úhly, vzájemná kontrola všech tří kalkulaček a falešné odpovědi IBM, které lžou. Našli jsme a opravili 7 chyb (viz changelog).

> **ELI5 — jedním dechem:** Snažili jsme se ho rozbít, našli jsme 7 chyb a opravili je.

[Changelog](CHANGELOG.md)

## Stažení

Programy pro Windows, macOS (čip Apple a Intel) a Linux jsou přiloženy ke každému vydání. Vyberte si ten svůj níže.

**[Nejnovější vydání](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Uživatelská příručka (PDF)

Vysvětleno, jako byste měli 10 let, s drobným shrnutím pro pětileté dítě po každé kapitole. Stejná příručka v 8 jazycích.

**[Stáhnout příručku (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Všechny jazyky: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — jedním dechem:** Vyberte svůj počítač, stáhněte, hotovo. Příručka je PDF.

## Licence

Zatím nebyla stanovena žádná licence (rozhodnutí autora).

---
Vytvořeno s Claudem. Pouze simulace: netvrdí se žádná kvantová výhoda.
