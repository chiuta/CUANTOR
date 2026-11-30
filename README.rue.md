# CUANTOR

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · **Русиньскый язык** · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

> Симулатор квантового компютера про ваш стол: од 5 до 1000 кубітів, з росписом в стилю IBM Quantum Composer.

**Є то удаваный квантовый компютер в вашім компютері: точна математика, але не справдьиве квантове желїзо.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — єднов дыхов:** CUANTOR є квантовый компютер-бавка на вашім екрані. Клацате на барвны кубкы, пригнете Run і відите одповідь. Є то удавано, не правда.

## Што робить

- Рисовачка як Composer од IBM: выберете барвны кубкы (брамы), положите їх на лінії (кубіты) і позераете, як стовпцї і куля показуют, што ся діє. Текстова панела пише тото саме коло в OpenQASM і Qiskit, на живо.
- Три рахункы внутры: єден, што памятат кажде чісло (до 28 кубітів), єден барз скоры про простї брамы (до 4096 кубітів) і єден про кола лем з пару розвітвеньями.
- Може ся рішіти посеред бігу (measure, reset, if). Можете выдумати властны брамы, придати удаваны хыбы (шум) і повторити кажде выслїдок зо seed.
- Чітат файлы OpenQASM 2.0 і 3.0 і зберігат до OpenQASM 3.0 або Qiskit.
- Спілкує ся з IBM Quantum: одкрийте своє коло в IBM Composer або пошліте го на справдьиву машину IBM зо своїм ключом облїковкы.
- Говорить 8 языками: румунськым, анґліцькым, французькым, нїмецькым, іспаньськым, італьскым, портуґальскым, мадярськым.
- Бігат на Windows, macOS і Linux. Внутры є єден проєкт Rust зо штырьма частьми: ядро, окно, командный рядок і звязок з IBM.

> **ELI5 — єднов дыхов:** Барвны кубкы, три рахункы, 8 языків, робить на кажім компютері.

## Фізічны границї

Кажде додатне кубіт подвоює роботу, як зошыт, де кажде нове кубіт подвоює сторінкы. 24 кубіты потребують коло 256 MiB, 28 кубітів коло 4 GiB. Потім робят лем простї взорцї. Купа 1000 кубітів, што ся вшыткы годят (GHZ), бігат одразу; случайне коло з 1000 кубітів є неможне про кажый звычайный компютер.

> **ELI5 — єднов дыхов:** Веце кубітів значіть барз веце роботы. Простї взорцї можут быти великанськы; змішаны ніт.

## Скоры початок

Найлегше: скачайте проґраму (видьте Скачаня) і двараз клацнїте на cuantor-gui. Жебы сте го зобудовали самы з теперішнім набором Rust:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — єднов дыхов:** Скачайте, двараз клацнїте на cuantor-gui, бавте ся.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: в CUANTOR пригнїте «Open in IBM Composer». Зберігне ся файл .qasm. В Composer од IBM выберте File → Upload .qasm file.
- Справдьива машина: вложте свій ключ IBM, instance (CRN) і назву машины до IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN і IBM_QUANTUM_BACKEND (або до ~/.config/cuantor/ibm.json), потім запустїте `cuantor ibm run circuit.qasm --backend NAME`. Ключ ніколи не выходить з вашого компютера, окрем жебы пійти до IBM.

> Чесне предупрежджіня: тота часть ищі не была выпробована на справдьивій машині IBM, лем на удаваным серверї і проти вбудованого симулатора. Можут быти потрібны малы поправкы. Кола з reset або if не можна послати.

> **ELI5 — єднов дыхов:** Можете послати своє коло на сайт IBM або на справдьиву машину IBM. Справдьиву машину мы ищі не пробовали.

## Якость і ревізія

Перед верзіёв 0.2.1 мы барз силно пробовали зламати проґраму: 59 автоматічных тестів, случайный смітя на входї, кола зроблены жебы зіїсти цалу память, неможны углы, три рахункы перевірены єден проти другого і фалшывы одповіды IBM, што брешут. Найшли мы і справили 7 хыб (видьте changelog).

> **ELI5 — єднов дыхов:** Барз силно мы го пробовали зламати, найшли 7 хыб і справили їх.

[Changelog](CHANGELOG.md)

## Скачаня

Проґрамы про Windows, macOS (чіп Apple і Intel) і Linux суть придане ку кажды выданю. Выберте свій ниже.

**[Остатнє выданя](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Порадник про хоснователя (PDF)

Выясненый так, як бысте мали 10 років, з малым резюме про пятрочного по кажды главі. Тот самый порадник в 8 языках.

**[Скачайте порадник (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Вшыткы языкы: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — єднов дыхов:** Выберте свій компютер, скачайте, готово. Порадник є PDF.

## Ліценція

Ліценція ищі не была встановлена (выбор автора).

---
Зроблене з Claude. Лем симуляція: жадна квантова перевага ся не твердить.
