# CUANTOR

[English](README.md) · **Română** · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

> Un simulator de calculator cuantic pentru desktop: de la 5 până la 1000 de qubiți, cu o interfață în stilul IBM Quantum Composer.

**Este un calculator cuantic închipuit în interiorul calculatorului tău: matematică exactă, dar nu hardware cuantic real.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — într-o suflare:** CUANTOR este un calculator cuantic de jucărie pe ecranul tău. Faci clic pe blocuri colorate, apeși Run și vezi răspunsul. E doar închipuit, nu cel adevărat.

## Ce face

- O planșă de desen ca Composer-ul de la IBM: alegi blocuri colorate (porți), le pui pe linii (qubiți) și urmărești cum bare și o bilă arată ce se întâmplă. Un panou de text scrie în direct același circuit în OpenQASM și Qiskit.
- Trei calculatoare în interior: unul care ține minte fiecare număr (până la 28 de qubiți), unul foarte rapid pentru porți simple (până la 4096 de qubiți) și unul pentru circuite cu doar câteva ramificații.
- Poate lua decizii în mijlocul unei rulări (măsurare, reset, if). Îți poți inventa propriile porți, poți adăuga erori închipuite (zgomot) și poți repeta orice rezultat cu un seed.
- Citește fișiere OpenQASM 2.0 și 3.0 și salvează în OpenQASM 3.0 sau Qiskit.
- Comunică cu IBM Quantum: deschide-ți circuitul în IBM Composer sau trimite-l unei mașini IBM reale cu cheia contului tău.
- Vorbește 8 limbi: română, engleză, franceză, germană, spaniolă, italiană, portugheză, maghiară.
- Rulează pe Windows, macOS și Linux. În interior este un singur proiect Rust cu patru părți: nucleu, fereastră, linie de comandă și legătura cu IBM.

> **ELI5 — într-o suflare:** Blocuri colorate, trei calculatoare, 8 limbi, merge pe orice calculator.

## Limite fizice

Fiecare qubit în plus dublează munca, ca un caiet în care fiecare qubit nou dublează numărul de pagini. 24 de qubiți au nevoie de aproximativ 256 MiB, 28 de qubiți de aproximativ 4 GiB. După aceea funcționează doar tiparele simple. Un grup de 1000 de qubiți care sunt toți de acord (GHZ) rulează instantaneu; un circuit aleatoriu de 1000 de qubiți este imposibil pentru orice calculator obișnuit.

> **ELI5 — într-o suflare:** Mai mulți qubiți înseamnă mult mai multă muncă. Tiparele simple pot fi uriașe; cele încâlcite, nu.

## Pornire rapidă

Cel mai simplu: descarcă programul (vezi Descărcare) și fă dublu clic pe cuantor-gui. Ca să îl compilezi singur cu un toolchain Rust actual:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — într-o suflare:** Descarci, faci dublu clic pe cuantor-gui, te joci.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: în CUANTOR apasă „Open in IBM Composer”. Se salvează un fișier .qasm. În Composer-ul IBM alege File → Upload .qasm file.
- O mașină reală: pune cheia ta IBM, instanța (CRN) și numele mașinii în IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN și IBM_QUANTUM_BACKEND (sau în ~/.config/cuantor/ibm.json), apoi rulează `cuantor ibm run circuit.qasm --backend NAME`. Cheia nu părăsește calculatorul tău decât pentru a ajunge la IBM.

> Avertisment sincer: această parte nu a fost încă încercată pe o mașină IBM reală, ci doar pe un server simulat și față de simulatorul încorporat. Pot fi necesare mici corecții. Circuitele cu reset sau if nu pot fi trimise.

> **ELI5 — într-o suflare:** Poți trimite circuitul pe site-ul IBM sau unei mașini IBM reale. Mașina reală nu am încercat-o încă.

## Calitate și audit

Înainte de versiunea 0.2.1 am încercat din răsputeri să stricăm programul: 59 de teste automate, date de intrare aleatorii fără sens, circuite făcute să consume toată memoria, unghiuri imposibile, cele trei calculatoare verificate unul față de celălalt și răspunsuri IBM false care mint. Am găsit și corectat 7 erori (vezi jurnalul de modificări).

> **ELI5 — într-o suflare:** Am încercat din răsputeri să-l stricăm, am găsit 7 erori și le-am corectat.

[Jurnal de modificări](CHANGELOG.md)

## Descărcare

Programele pentru Windows, macOS (cip Apple și Intel) și Linux sunt atașate fiecărei versiuni. Alege-l pe al tău mai jos.

**[Ultima versiune](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Ghidul utilizatorului (PDF)

Explicat ca pentru un copil de 10 ani, cu un mic rezumat pentru un copil de 5 ani după fiecare capitol. Același ghid în 8 limbi.

**[Descarcă ghidul (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Toate limbile: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — într-o suflare:** Alege-ți calculatorul, descarcă, gata. Ghidul este un PDF.

## Licență

Nu a fost stabilită încă nicio licență (alegerea autorului).

---
Construit cu Claude. Doar simulare: nu se pretinde niciun avantaj cuantic.
