# CUANTOR

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · **Српски** · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

> Симулатор квантног рачунара за ваш радни сто: од 5 до 1000 кубита, са интерфејсом у стилу IBM Quantum Composer.

**То је лажни квантни рачунар унутар вашег рачунара: тачна математика, али не прави квантни хардвер.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — у једном даху:** CUANTOR је играчка квантни рачунар на вашем екрану. Кликнете на обојене блокове, притиснете Run и видите одговор. Лажан је, није прави.

## Шта ради

- Табла за цртање као IBM-ов Composer: изаберите обојене блокове (капије), ставите их на линије (кубите) и гледајте како стубићи и лопта показују шта се дешава. Текстуални панел уживо исписује исто коло у OpenQASM-у и Qiskit-у.
- Унутра су три калкулатора: један који памти сваки број (до 28 кубита), један супербрз за једноставне капије (до 4096 кубита) и један за кола са само неколико грана.
- Може да одлучује усред извршавања (мерење, reset, if). Можете измислити сопствене капије, додати лажне грешке (шум) и поновити било који резултат помоћу seed-а.
- Чита OpenQASM 2.0 и 3.0 датотеке, а чува у OpenQASM 3.0 или Qiskit.
- Комуницира са IBM Quantum: отворите своје коло у IBM Composer-у или га пошаљите на праву IBM машину помоћу кључа свог налога.
- Говори 8 језика: румунски, енглески, француски, немачки, шпански, италијански, португалски, мађарски.
- Ради на Windows-у, macOS-у и Linux-у. Унутра је један Rust пројекат са четири дела: језгро, прозор, командна линија и веза са IBM-ом.

> **ELI5 — у једном даху:** Обојени блокови, три калкулатора, 8 језика, ради на сваком рачунару.

## Физичка ограничења

Сваки додатни кубит удвостручује посао, као свеска у којој сваки нови кубит удвостручује странице. 24 кубита требају око 256 MiB, 28 кубита око 4 GiB. После тога раде само једноставни обрасци. Група од 1000 кубита који се сви слажу (GHZ) ради тренутно; насумично коло од 1000 кубита немогуће је за било који обичан рачунар.

> **ELI5 — у једном даху:** Више кубита значи много више посла. Једноставни обрасци могу бити огромни; неуредни не могу.

## Брзи почетак

Најлакше: преузмите програм (погледајте Преузимање) и двапут кликните на cuantor-gui. Да га сами изградите помоћу актуелног Rust алата:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — у једном даху:** Преузмите, двапут кликните на cuantor-gui, играјте се.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: у CUANTOR-у притисните „Open in IBM Composer“. Чува се .qasm датотека. У IBM-овом Composer-у изаберите File → Upload .qasm file.
- Права машина: ставите свој IBM кључ, инстанцу (CRN) и име машине у IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN и IBM_QUANTUM_BACKEND (или у ~/.config/cuantor/ibm.json), затим покрените `cuantor ibm run circuit.qasm --backend NAME`. Кључ никада не напушта ваш рачунар, осим да би стигао до IBM-а.

> Искрено упозорење: овај део још није испробан на правој IBM машини, само на лажном серверу и у односу на уграђени симулатор. Могуће су потребне мале исправке. Кола са reset или if не могу се послати.

> **ELI5 — у једном даху:** Своје коло можете послати на IBM-ов сајт или на праву IBM машину. Праву машину још нисмо пробали.

## Квалитет и ревизија

Пре верзије 0.2.1 свом снагом смо покушали да сломимо програм: 59 аутоматских тестова, насумични бесмислени улази, кола направљена да поједу сву меморију, немогући углови, три калкулатора проверена један према другом и лажни IBM одговори који лажу. Нашли смо и исправили 7 грешака (погледајте дневник измена).

> **ELI5 — у једном даху:** Свом снагом смо покушали да га сломимо, нашли 7 грешака и исправили их.

[Дневник измена](CHANGELOG.md)

## Преузимање

Програми за Windows, macOS (Apple чип и Intel) и Linux приложени су уз свако издање. Изаберите свој испод.

**[Најновије издање](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Кориснички водич (PDF)

Објашњено као да имате 10 година, са малим резимеом за петогодишњака после сваког поглавља. Исти водич на 8 језика.

**[Преузмите водич (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Сви језици: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — у једном даху:** Изаберите свој рачунар, преузмите, готово. Водич је PDF.

## Лиценца

Лиценца још није постављена (избор аутора).

---
Направљено уз Claude. Само симулација: не тврди се никаква квантна предност.
