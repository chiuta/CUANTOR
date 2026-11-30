# CUANTOR

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · **Magyar** · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

> Kvantumszámítógép-szimulátor az asztali gépedre: 5-től 1000 kubitig, IBM Quantum Composer stílusú felülettel.

**Ez egy színlelt kvantumszámítógép a számítógéped belsejében: pontos matematika, de nem valódi kvantumhardver.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — egy szuszra:** A CUANTOR egy játék kvantumszámítógép a képernyődön. Színes blokkokra kattintasz, megnyomod a Run gombot, és látod a választ. Csak színlelt, nem az igazi.

## Mit tud

- Egy rajztábla, mint az IBM Composere: válassz színes blokkokat (kapukat), tedd őket vonalakra (kubitekre), és nézd, hogyan mutatják oszlopok és egy gömb, mi történik. Egy szövegpanel élőben ugyanazt az áramkört írja le OpenQASM és Qiskit nyelven.
- Három számoló belül: az egyik minden számot megjegyez (legfeljebb 28 kubitig), egy szupergyors az egyszerű kapukhoz (legfeljebb 4096 kubitig), és egy a csak néhány elágazású áramkörökhöz.
- Futás közben is képes dönteni (mérés, reset, if). Kitalálhatod a saját kapuidat, színlelt hibákat (zajt) adhatsz hozzá, és bármely eredményt megismételhetsz egy seeddel.
- Beolvassa az OpenQASM 2.0 és 3.0 fájlokat, és OpenQASM 3.0 vagy Qiskit formátumban ment.
- Kapcsolódik az IBM Quantumhoz: nyisd meg az áramkörödet az IBM Composerben, vagy küldd el egy valódi IBM gépnek a saját fiókod kulcsával.
- 8 nyelven beszél: román, angol, francia, német, spanyol, olasz, portugál, magyar.
- Fut Windowson, macOS-en és Linuxon. Belül egyetlen Rust projekt van négy részből: mag, ablak, parancssor és IBM-kapcsolat.

> **ELI5 — egy szuszra:** Színes blokkok, három számoló, 8 nyelv, minden számítógépen működik.

## Fizikai korlátok

Minden további kubit megduplázza a munkát, mint egy füzet, amelyben minden új kubit megduplázza az oldalakat. 24 kubithez nagyjából 256 MiB kell, 28 kubithez nagyjából 4 GiB. Ezután csak az egyszerű minták működnek. Egy 1000 kubites csoport, amelynek minden tagja egyetért (GHZ), azonnal lefut; egy véletlen 1000 kubites áramkör bármely átlagos számítógép számára lehetetlen.

> **ELI5 — egy szuszra:** Több kubit sokkal több munkát jelent. Az egyszerű minták lehetnek óriásiak; a rendezetlenek nem.

## Gyors kezdés

A legegyszerűbb: töltsd le a programot (lásd Letöltés), és kattints duplán a cuantor-gui-ra. Ha magad szeretnéd lefordítani egy friss Rust-eszközlánccal:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — egy szuszra:** Letöltöd, duplán kattintasz a cuantor-gui-ra, játszol.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: a CUANTORban nyomd meg az „Open in IBM Composer” gombot. Egy .qasm fájl mentődik. Az IBM Composerében válaszd a File → Upload .qasm file lehetőséget.
- Valódi gép: írd be az IBM-kulcsodat, a példányt (CRN) és a gép nevét az IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN és IBM_QUANTUM_BACKEND változókba (vagy a ~/.config/cuantor/ibm.json fájlba), majd futtasd: `cuantor ibm run circuit.qasm --backend NAME`. A kulcs sosem hagyja el a számítógépedet, kivéve, hogy eljusson az IBM-hez.

> Őszinte figyelmeztetés: ezt a részt még nem próbáltuk ki valódi IBM gépen, csak egy színlelt szerveren és a beépített szimulátorral szemben. Kisebb javításokra szükség lehet. A reset vagy if tartalmú áramkörök nem küldhetők el.

> **ELI5 — egy szuszra:** Elküldheted az áramkörödet az IBM weboldalára vagy egy valódi IBM gépnek. A valódi gépet még nem próbáltuk ki.

## Minőség és audit

A 0.2.1-es verzió előtt keményen próbáltuk elrontani a programot: 59 automatikus teszt, véletlenszerű értelmetlen bemenetek, az egész memóriát felfaló áramkörök, lehetetlen szögek, a három számoló egymás elleni ellenőrzése, és hazudó hamis IBM-válaszok. 7 hibát találtunk és javítottunk ki (lásd a változásnaplót).

> **ELI5 — egy szuszra:** Keményen próbáltuk elrontani, találtunk 7 hibát, és kijavítottuk őket.

[Változásnapló](CHANGELOG.md)

## Letöltés

A Windowsra, macOS-re (Apple-chip és Intel) és Linuxra készült programok minden kiadáshoz csatolva vannak. Válaszd ki a tiédet lent.

**[Legfrissebb kiadás](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Felhasználói útmutató (PDF)

Úgy elmagyarázva, mintha 10 éves lennél, minden fejezet után egy apró összefoglalóval egy 5 évesnek. Ugyanaz az útmutató 8 nyelven.

**[Az útmutató letöltése (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Minden nyelv: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — egy szuszra:** Válaszd ki a számítógéped, töltsd le, kész. Az útmutató egy PDF.

## Licenc

Még nincs licenc megadva (a szerző döntése).

---
Claude-dal készült. Csak szimuláció: kvantumelőnyt nem állítunk.
