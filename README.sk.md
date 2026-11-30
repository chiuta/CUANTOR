# CUANTOR

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · **Slovenčina** · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

> Simulátor kvantového počítača pre váš desktop: od 5 do 1000 qubitov, s rozhraním v štýle IBM Quantum Composer.

**Je to nepravý kvantový počítač vo vašom počítači: presná matematika, ale nie skutočný kvantový hardvér.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — jedným dychom:** CUANTOR je hračkársky kvantový počítač na vašej obrazovke. Kliknete na farebné bloky, stlačíte Run a uvidíte odpoveď. Je len naoko, nie skutočný.

## Čo robí

- Kresliaca tabuľa ako Composer od IBM: vyberte farebné bloky (brány), položte ich na čiary (qubity) a sledujte, ako stĺpce a guľa ukazujú, čo sa deje. Textový panel zapisuje ten istý obvod naživo v OpenQASM a Qiskit.
- Vnútri sú tri kalkulačky: jedna, ktorá si pamätá každé číslo (až 28 qubitov), jedna superrýchla pre jednoduché brány (až 4096 qubitov) a jedna pre obvody iba s niekoľkými vetvami.
- Dokáže sa rozhodovať počas behu (meranie, reset, if). Môžete si vymyslieť vlastné brány, pridať nepravé chyby (šum) a zopakovať akýkoľvek výsledok pomocou seedu.
- Číta súbory OpenQASM 2.0 a 3.0 a ukladá v OpenQASM 3.0 alebo Qiskit.
- Komunikuje s IBM Quantum: otvorte svoj obvod v IBM Composer alebo ho pošlite na skutočný stroj IBM pomocou kľúča vlastného účtu.
- Hovorí 8 jazykmi: rumunsky, anglicky, francúzsky, nemecky, španielsky, taliansky, portugalsky, maďarsky.
- Beží na Windows, macOS a Linux. Vnútri je jediný projekt v Ruste so štyrmi časťami: jadro, okno, príkazový riadok a prepojenie s IBM.

> **ELI5 — jedným dychom:** Farebné bloky, tri kalkulačky, 8 jazykov, funguje na každom počítači.

## Fyzikálne limity

Každý ďalší qubit zdvojnásobí prácu, ako zošit, v ktorom každý nový qubit zdvojnásobí počet strán. 24 qubitov potrebuje približne 256 MiB, 28 qubitov približne 4 GiB. Potom fungujú iba jednoduché vzory. Skupina 1000 qubitov, ktoré sa všetky zhodujú (GHZ), sa spustí okamžite; náhodný obvod s 1000 qubitmi je pre akýkoľvek bežný počítač nemožný.

> **ELI5 — jedným dychom:** Viac qubitov znamená oveľa viac práce. Jednoduché vzory môžu byť obrovské; neusporiadané nie.

## Rýchly štart

Najjednoduchšie: stiahnite si program (pozrite Stiahnutie) a dvakrát kliknite na cuantor-gui. Ak ho chcete zostaviť sami s aktuálnou sadou nástrojov Rust:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — jedným dychom:** Stiahnite, dvakrát kliknite na cuantor-gui, hrajte sa.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: v CUANTOR stlačte „Open in IBM Composer“. Uloží sa súbor .qasm. V Composeri od IBM vyberte File → Upload .qasm file.
- Skutočný stroj: vložte svoj kľúč IBM, inštanciu (CRN) a názov stroja do IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN a IBM_QUANTUM_BACKEND (alebo do ~/.config/cuantor/ibm.json), potom spustite `cuantor ibm run circuit.qasm --backend NAME`. Kľúč nikdy neopustí váš počítač, iba ak ide k IBM.

> Úprimné upozornenie: táto časť ešte nebola vyskúšaná na skutočnom stroji IBM, iba na nepravom serveri a voči vstavanému simulátoru. Môžu byť potrebné malé opravy. Obvody s reset alebo if sa nedajú odoslať.

> **ELI5 — jedným dychom:** Svoj obvod môžete poslať na web IBM alebo na skutočný stroj IBM. Skutočný stroj sme ešte nevyskúšali.

## Kvalita a audit

Pred verziou 0.2.1 sme sa zo všetkých síl snažili program pokaziť: 59 automatických testov, náhodné nezmyselné vstupy, obvody vytvorené tak, aby zožrali všetku pamäť, nemožné uhly, tri kalkulačky overené jedna voči druhej a falošné odpovede IBM, ktoré klamú. Našli sme a opravili 7 chýb (pozrite zoznam zmien).

> **ELI5 — jedným dychom:** Zo všetkých síl sme sa ho snažili pokaziť, našli sme 7 chýb a opravili ich.

[Zoznam zmien](CHANGELOG.md)

## Stiahnutie

Programy pre Windows, macOS (čip Apple a Intel) a Linux sú pripojené ku každému vydaniu. Vyberte si svoj nižšie.

**[Najnovšie vydanie](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Používateľská príručka (PDF)

Vysvetlená, ako keby ste mali 10 rokov, s maličkým zhrnutím pre päťročné dieťa po každej kapitole. Rovnaká príručka v 8 jazykoch.

**[Stiahnuť príručku (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Všetky jazyky: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — jedným dychom:** Vyberte si počítač, stiahnite, hotovo. Príručka je PDF.

## Licencia

Zatiaľ nebola nastavená žiadna licencia (voľba autora).

---
Vytvorené s Claude. Iba simulácia: netvrdí sa žiadna kvantová výhoda.
