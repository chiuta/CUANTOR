# CUANTOR

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · **Македонски** · [Esperanto](README.eo.md) · [Latina](README.la.md)

> Симулатор на квантен компјутер за вашата работна површина: од 5 до 1000 кубити, со интерфејс во стилот на IBM Quantum Composer.

**Тоа е привиден квантен компјутер во вашиот компјутер: точна математика, но не вистински квантен хардвер.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — со еден здив:** CUANTOR е квантен компјутер играчка на вашиот екран. Кликате на обоени коцки, притискате Run и го гледате одговорот. Е привиден, не вистински.

## Што прави

- Табла за цртање како Composer на IBM: избирате обоени коцки (порти), ги ставате на линии (кубити) и гледате како столбовите и топката покажуваат што се случува. Текстуален панел го запишува истото коло во OpenQASM и Qiskit, во живо.
- Три калкулатори внатре: еден што го памти секој број (до 28 кубити), еден многу брз за едноставни порти (до 4096 кубити) и еден за кола со само неколку разгранувања.
- Може да одлучува среде извршување (measure, reset, if). Можете да измислувате свои порти, да додавате привидни грешки (шум) и да го повторите секој резултат со seed.
- Чита датотеки OpenQASM 2.0 и 3.0 и зачувува во OpenQASM 3.0 или Qiskit.
- Комуницира со IBM Quantum: отворете го вашето коло во IBM Composer или испратете го на вистинска машина на IBM со вашиот сопствен клуч од сметката.
- Зборува 8 јазици: романски, англиски, француски, германски, шпански, италијански, португалски, унгарски.
- Работи на Windows, macOS и Linux. Внатре е еден проект во Rust со четири дела: јадро, прозорец, командна линија и врска со IBM.

> **ELI5 — со еден здив:** Обоени коцки, три калкулатори, 8 јазици, работи на секој компјутер.

## Физички граници

Секој дополнителен кубит ја удвојува работата, како тетратка во која секој нов кубит ги удвојува страниците. 24 кубити бараат околу 256 MiB, 28 кубити околу 4 GiB. Потоа функционираат само едноставни шеми. Група од 1000 кубити што сите се согласуваат (GHZ) се извршува веднаш; случајно коло од 1000 кубити е невозможно за секој обичен компјутер.

> **ELI5 — со еден здив:** Повеќе кубити значи многу повеќе работа. Едноставните шеми можат да бидат огромни; нередот не.

## Брз почеток

Најлесно: преземете ја програмата (видете Преземање) и кликнете двапати на cuantor-gui. За самите да ја изградите со тековен алатник за Rust:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — со еден здив:** Преземете, кликнете двапати на cuantor-gui, играјте.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: во CUANTOR притиснете „Open in IBM Composer“. Се зачувува датотека .qasm. Во Composer на IBM изберете File → Upload .qasm file.
- Вистинска машина: ставете го вашиот клуч од IBM, instance (CRN) и името на машината во IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN и IBM_QUANTUM_BACKEND (или во ~/.config/cuantor/ibm.json), потоа извршете `cuantor ibm run circuit.qasm --backend NAME`. Клучот никогаш не го напушта вашиот компјутер освен за да отиде кај IBM.

> Искрено предупредување: овој дел сѐ уште не е испробан на вистинска машина на IBM, само на привиден сервер и наспроти вградениот симулатор. Можеби се потребни мали поправки. Колата со reset или if не можат да се испратат.

> **ELI5 — со еден здив:** Можете да го испратите вашето коло на веб-страницата на IBM или на вистинска машина на IBM. Вистинската машина сѐ уште не сме ја испробале.

## Квалитет и ревизија

Пред верзијата 0.2.1 многу се трудевме да ја расипеме програмата: 59 автоматски тестови, случајно ѓубре на влез, кола направени да ја изедат целата меморија, невозможни агли, трите калкулатори проверени еден со друг и лажни одговори од IBM што лажат. Најдовме и поправивме 7 грешки (видете го changelog).

> **ELI5 — со еден здив:** Многу се трудевме да ја расипеме, најдовме 7 грешки и ги поправивме.

[Changelog](CHANGELOG.md)

## Преземање

Програми за Windows, macOS (чип на Apple и Intel) и Linux се приложени кон секое издание. Изберете ја вашата подолу.

**[Последно издание](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Упатство за корисникот (PDF)

Објаснето како да имате 10 години, со мал резиме за петгодишно дете по секое поглавје. Истото упатство на 8 јазици.

**[Преземете го упатството (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Сите јазици: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — со еден здив:** Изберете го вашиот компјутер, преземете, готово. Упатството е PDF.

## Лиценца

Сѐ уште не е утврдена лиценца (избор на авторот).

---
Изградено со Claude. Само симулација: не се тврди квантна предност.
