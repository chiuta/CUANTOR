# CUANTOR

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · **Polski** · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

> Symulator komputera kwantowego na twój pulpit: od 5 do 1000 kubitów, z interfejsem w stylu IBM Quantum Composer.

**To udawany komputer kwantowy wewnątrz twojego komputera: dokładna matematyka, ale nie prawdziwy sprzęt kwantowy.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — jednym tchem:** CUANTOR to zabawkowy komputer kwantowy na twoim ekranie. Klikasz kolorowe klocki, naciskasz Run i widzisz odpowiedź. To udawane, nie prawdziwe.

## Co potrafi

- Tablica do rysowania jak IBM Composer: wybierasz kolorowe klocki (bramki), układasz je na liniach (kubity) i patrzysz, jak słupki i kulka pokazują, co się dzieje. Panel tekstowy zapisuje ten sam obwód w OpenQASM i Qiskit, na żywo.
- W środku trzy kalkulatory: jeden, który pamięta każdą liczbę (do 28 kubitów), jeden superszybki dla prostych bramek (do 4096 kubitów) i jeden dla obwodów tylko z kilkoma rozgałęzieniami.
- Potrafi decydować w trakcie przebiegu (measure, reset, if). Możesz wymyślać własne bramki, dodawać udawane błędy (szum) i powtarzać dowolny wynik za pomocą ziarna (seed).
- Czyta pliki OpenQASM 2.0 i 3.0 oraz zapisuje do OpenQASM 3.0 lub Qiskit.
- Łączy się z IBM Quantum: otwórz swój obwód w IBM Composer albo wyślij go na prawdziwą maszynę IBM za pomocą własnego klucza konta.
- Mówi w 8 językach: rumuńskim, angielskim, francuskim, niemieckim, hiszpańskim, włoskim, portugalskim, węgierskim.
- Działa w systemach Windows, macOS i Linux. W środku jest jeden projekt w Rust z czterema częściami: rdzeniem, oknem, wierszem poleceń i łączem z IBM.

> **ELI5 — jednym tchem:** Kolorowe klocki, trzy kalkulatory, 8 języków, działa na każdym komputerze.

## Granice fizyczne

Każdy dodatkowy kubit podwaja pracę, jak zeszyt, w którym każdy nowy kubit podwaja liczbę stron. 24 kubity potrzebują około 256 MiB, 28 kubitów około 4 GiB. Potem działają już tylko proste wzory. Grupa 1000 kubitów, które wszystkie się zgadzają (GHZ), działa natychmiast; losowy obwód z 1000 kubitów jest niemożliwy dla jakiegokolwiek zwykłego komputera.

> **ELI5 — jednym tchem:** Więcej kubitów to dużo więcej pracy. Proste wzory mogą być ogromne; bałaganiarskie nie.

## Szybki start

Najłatwiej: pobierz program (zobacz Pobieranie) i kliknij dwukrotnie cuantor-gui. Aby zbudować go samodzielnie za pomocą aktualnego zestawu narzędzi Rust:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — jednym tchem:** Pobierz, kliknij dwukrotnie cuantor-gui, baw się.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: w CUANTOR naciśnij „Open in IBM Composer”. Zapisze się plik .qasm. W IBM Composer wybierz File → Upload .qasm file.
- Prawdziwa maszyna: wpisz swój klucz IBM, instancję (CRN) i nazwę maszyny w IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN i IBM_QUANTUM_BACKEND (albo w ~/.config/cuantor/ibm.json), a następnie uruchom `cuantor ibm run circuit.qasm --backend NAME`. Klucz nigdy nie opuszcza twojego komputera, poza wysłaniem go do IBM.

> Szczere ostrzeżenie: ta część nie była jeszcze wypróbowana na prawdziwej maszynie IBM, tylko na udawanym serwerze i na wbudowanym symulatorze. Mogą być potrzebne drobne poprawki. Obwodów z reset lub if nie można wysłać.

> **ELI5 — jednym tchem:** Możesz wysłać swój obwód na stronę IBM albo na prawdziwą maszynę IBM. Prawdziwej maszyny jeszcze nie próbowaliśmy.

## Jakość i audyt

Przed wersją 0.2.1 bardzo staraliśmy się zepsuć program: 59 testów automatycznych, losowe śmieci na wejściu, obwody stworzone, by zjeść całą pamięć, niemożliwe kąty, wzajemne sprawdzenie trzech kalkulatorów i fałszywe odpowiedzi IBM, które kłamią. Znaleźliśmy i naprawiliśmy 7 błędów (zobacz changelog).

> **ELI5 — jednym tchem:** Bardzo się staraliśmy to zepsuć, znaleźliśmy 7 błędów i naprawiliśmy je.

[Changelog](CHANGELOG.md)

## Pobieranie

Programy dla Windows, macOS (układ Apple i Intel) i Linux są dołączone do każdego wydania. Wybierz swój poniżej.

**[Najnowsze wydanie](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Podręcznik użytkownika (PDF)

Wyjaśniony tak, jakbyś miał 10 lat, z maleńkim streszczeniem dla pięciolatka po każdym rozdziale. Ten sam podręcznik w 8 językach.

**[Pobierz podręcznik (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Wszystkie języki: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — jednym tchem:** Wybierz swój komputer, pobierz, gotowe. Podręcznik to PDF.

## Licencja

Nie ustalono jeszcze żadnej licencji (decyzja autora).

---
Zbudowano z Claude. Tylko symulacja: nie twierdzi się żadnej przewagi kwantowej.
