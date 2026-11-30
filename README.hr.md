# CUANTOR

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · **Hrvatski** · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

> Simulator kvantnog računala za vašu radnu površinu: od 5 do 1000 kubita, sa sučeljem u stilu IBM Quantum Composera.

**To je lažno kvantno računalo unutar vašeg računala: točna matematika, ali ne pravi kvantni hardver.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — u jednom dahu:** CUANTOR je kvantno računalo igračka na vašem zaslonu. Kliknete obojene blokove, pritisnete Run i vidite odgovor. Nije pravo, samo je za šalu.

## Što radi

- Ploča za crtanje poput IBM-ova Composera: odaberite obojene blokove (vrata), stavite ih na linije (kubite) i gledajte kako stupci i kugla pokazuju što se događa. Tekstni panel uživo ispisuje isti krug u OpenQASM-u i Qiskitu.
- Unutra su tri kalkulatora: jedan koji pamti svaki broj (do 28 kubita), jedan superbrz za jednostavna vrata (do 4096 kubita) i jedan za krugove s tek nekoliko grana.
- Može odlučivati usred izvođenja (mjerenje, reset, if). Možete izmisliti vlastita vrata, dodati lažne pogreške (šum) i ponoviti bilo koji rezultat pomoću seeda.
- Čita datoteke OpenQASM 2.0 i 3.0 te sprema u OpenQASM 3.0 ili Qiskit.
- Komunicira s IBM Quantumom: otvorite svoj krug u IBM Composeru ili ga pošaljite na pravi IBM-ov stroj pomoću ključa vlastitog računa.
- Govori 8 jezika: rumunjski, engleski, francuski, njemački, španjolski, talijanski, portugalski, mađarski.
- Radi na Windowsima, macOS-u i Linuxu. Unutra je jedan Rust projekt s četiri dijela: jezgra, prozor, naredbeni redak i veza s IBM-om.

> **ELI5 — u jednom dahu:** Obojeni blokovi, tri kalkulatora, 8 jezika, radi na svakom računalu.

## Fizička ograničenja

Svaki dodatni kubit udvostručuje posao, poput bilježnice u kojoj svaki novi kubit udvostručuje stranice. 24 kubita trebaju oko 256 MiB, 28 kubita oko 4 GiB. Nakon toga rade samo jednostavni obrasci. Skupina od 1000 kubita koji se svi slažu (GHZ) izvodi se trenutačno; nasumičan krug od 1000 kubita nemoguć je za bilo koje obično računalo.

> **ELI5 — u jednom dahu:** Više kubita znači puno više posla. Jednostavni obrasci mogu biti golemi; neuredni ne mogu.

## Brzi početak

Najlakše: preuzmite program (pogledajte Preuzimanje) i dvaput kliknite cuantor-gui. Da ga sami izgradite s aktualnim Rust alatnim lancem:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — u jednom dahu:** Preuzmite, dvaput kliknite cuantor-gui, igrajte se.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: u CUANTOR-u pritisnite „Open in IBM Composer”. Sprema se datoteka .qasm. U IBM-ovu Composeru odaberite File → Upload .qasm file.
- Pravi stroj: stavite svoj IBM ključ, instancu (CRN) i naziv stroja u IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN i IBM_QUANTUM_BACKEND (ili u ~/.config/cuantor/ibm.json), zatim pokrenite `cuantor ibm run circuit.qasm --backend NAME`. Ključ nikada ne napušta vaše računalo, osim da bi stigao do IBM-a.

> Iskreno upozorenje: ovaj dio još nije isproban na pravom IBM-ovu stroju, samo na lažnom poslužitelju i u odnosu na ugrađeni simulator. Možda će trebati manji popravci. Krugovi s reset ili if ne mogu se poslati.

> **ELI5 — u jednom dahu:** Svoj krug možete poslati na IBM-ovu web-stranicu ili na pravi IBM-ov stroj. Pravi stroj još nismo isprobali.

## Kvaliteta i revizija

Prije verzije 0.2.1 svim smo se silama trudili slomiti program: 59 automatskih testova, nasumični besmisleni ulazi, krugovi napravljeni da pojedu svu memoriju, nemogući kutovi, tri kalkulatora provjerena jedan prema drugome i lažni IBM-ovi odgovori koji lažu. Našli smo i popravili 7 pogrešaka (pogledajte dnevnik promjena).

> **ELI5 — u jednom dahu:** Svim smo se silama trudili slomiti ga, našli smo 7 pogrešaka i popravili ih.

[Dnevnik promjena](CHANGELOG.md)

## Preuzimanje

Programi za Windows, macOS (Apple čip i Intel) i Linux priloženi su uz svako izdanje. Odaberite svoj u nastavku.

**[Najnovije izdanje](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Korisnički priručnik (PDF)

Objašnjen kao da imate 10 godina, s malim sažetkom za petogodišnjaka nakon svakog poglavlja. Isti priručnik na 8 jezika.

**[Preuzmite priručnik (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Svi jezici: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — u jednom dahu:** Odaberite svoje računalo, preuzmite, gotovo. Priručnik je PDF.

## Licencija

Licencija još nije postavljena (izbor autora).

---
Izgrađeno uz Claude. Samo simulacija: ne tvrdi se nikakva kvantna prednost.
