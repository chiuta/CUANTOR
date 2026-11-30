# CUANTOR

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · **Romani čhib** · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

> Jek simulatoro kvantiko kompjuteroso pe ćiro desktop: katar 5 dži ko 1000 kubiturja, e interfaca sar IBM Quantum Composer.

**Si jek kvantiko kompjuteroso khelimasko andre ćiro kompjuteroso: matematika tačno, ama na čačuno kvantiko hardveroso.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — ko jek definas:** CUANTOR si jek kvantiko kompjuteroso sar ćhavorenge xelimata pe ćiro ekrano. Klikines pe rangvale blokurja, dines pe Run thaj dikhes o ćaćipen. Si khelimasko, na o čačuno.

## So kerel

- Jek taxta vaš te ćhines sar o Composer katar IBM: ćhin rangvale blokurja (vudarja), ćhiv len pe linii (kubiturja) thaj dikh sar o stupurja thaj jek bolda sikavena so ovel. Jek panelo e lilesko ćhinel ando ağes e isti sxema ano OpenQASM thaj Qiskit.
- Trin kalkulatorja andre: jek save gindil sa e numerurja (dži ko 28 kubiturja), jek zurales ṭikno vaš e saste vudarja (dži ko 4096 kubiturja) thaj jek vaš e sxemi save si numa kotor brančuri.
- Šaj lel odova so kamel maškar o ćalaripen (merimos, reset, if). Šaj ćhines ćire vudarja, šaj ćhives khelimaske sbagliurja (zgomotos) thaj šaj ćhines palpale sa o rezultato e seed-ea.
- Genel e fajlurja OpenQASM 2.0 thaj 3.0 thaj lel len ano OpenQASM 3.0 vaj Qiskit.
- Vakjarel e IBM Quantum-ea: putar ćiri sxema ano IBM Composer vaj bićhal la ko jek čačuno mašina IBM e ćiro kluči katar ćiro konto.
- Vakjarel ko 8 čhiba: romaneste, anglikane, frančuzike, nemcike, spaniolike, italiakane, portugalike, ungrike.
- Kerel butji pe Windows, macOS thaj Linux. Andre si jek projekto Rust e štar kotora: nukleo, prozoro, linia e komandengi thaj e IBM-eskeri ćhinavni.

> **ELI5 — ko jek definas:** Rangvale blokurja, trin kalkulatorja, 8 čhiba, kerel butji pe sa e kompjuterurja.

## Fizikane limite

Sako kubit ando maj kerel dujto e butji, sar jek tetradka kaj sako nevo kubit kerel dujto e fletci. 24 kubiturja kamen kolokolo 256 MiB, 28 kubiturja kolokolo 4 GiB. Pale odova, kerena butji numa e sasto sikle. Jek grupa katar 1000 kubiturja save si sa ekhetane (GHZ) bihari ando ek momento; jek hazardo sxema katar 1000 kubiturja naj šajipen vaš ni jek kompjuteroso sar sa.

> **ELI5 — ko jek definas:** Maj but kubiturja si maj but butji. E laše sikle šaj si bare; e xarnale na.

## Zuralo startosko

Maj lašo: ćhuv tele o programo (dik Ćhuvipen tele) thaj ćhin duj drom pe cuantor-gui. Te kamos te kereš les korkoro e jek akanutni Rust toolchain:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — ko jek definas:** Ćhuv tele, ćhin duj drom pe cuantor-gui, xel.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: ano CUANTOR den pe «Open in IBM Composer». Ćhivel jek fajlo .qasm. Ano Composer katar IBM ćhin File → Upload .qasm file.
- Jek čačuno mašina: ćhiv ćiro kluči IBM, e instanca (CRN) thaj o nav e mašinako ano IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN thaj IBM_QUANTUM_BACKEND (vaj ano ~/.config/cuantor/ibm.json), pale kher `cuantor ibm run circuit.qasm --backend NAME`. O kluči ni kana naštil katar ćiro kompjuteroso, numa te džal ko IBM.

> Čačuno ćhuvipen-angle: kadava kotor ni sas dikhlo ko jek čačuno mašina IBM, numa ko jek khelimasko server thaj e simulatoro andro programo. Šaj trubul ṭikne ladžarimata. E sxemi e reset vaj if naštil te bićhalen.

> **ELI5 — ko jek definas:** Šaj bićhales ćiri sxema ko sajto IBM vaj ko jek čačuno mašina IBM. E čačuno mašina ni dikhlam la ađive.

## Kvaliteta thaj audito

Angle e versia 0.2.1 probisardam zurales te phagas o programo: 59 automatikane testurja, hazardo bi-ćhandosko input, sxemi kerde te xan sa e memoria, nasul uglurja, e trin kalkulatorja dikhle jek e aver, thaj falše ćacipena katar IBM save xoxaven. Arakhlam thaj thodam 7 sbagliurja (dik e lil e ćhimbimaske).

> **ELI5 — ko jek definas:** Probisardam zurales te phagas les, arakhlam 7 sbagliurja thaj thodam len ko than.

[Lil e ćhimbimaske](CHANGELOG.md)

## Ćhuvipen tele

E programa vaš Windows, macOS (čip Apple thaj Intel) thaj Linux si ćhide pe sako versia. Ćhin tiro tele.

**[Maj nevi versia](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Ghidos vaš o manuš so xasnil (PDF)

Phendo sar te aves 10 berš, e jek ṭikno xarnimos vaš jek ćhavo katar 5 berš palal sako kapitolo. O isto ghidos ko 8 čhiba.

**[Ćhuv tele o ghidos (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Sa e čhiba: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — ko jek definas:** Ćhin ćiro kompjuteroso, ćhuv tele, gata. O ghidos si jek PDF.

## Licenca

Ni si ćhivdi akana nisavi licenca (o ćhinibe e autoresko).

---
Kerdo e Claude-ea. Numa simulacia: ni kerel dava ni jek kvantiko avantažo.
