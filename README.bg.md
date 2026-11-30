# CUANTOR

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · **Български** · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

> Симулатор на квантов компютър за вашия работен плот: от 5 до 1000 кубита, с интерфейс в стила на IBM Quantum Composer.

**Това е на шега квантов компютър вътре във вашия компютър: точна математика, но не истински квантов хардуер.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — на един дъх:** CUANTOR е квантов компютър играчка на вашия екран. Щраквате върху цветни блокове, натискате Run и виждате отговора. Той е на шега, не е истинският.

## Какво прави

- Дъска за рисуване като Composer на IBM: изберете цветни блокове (вентили), поставете ги върху линии (кубити) и гледайте как стълбчета и топка показват какво се случва. Текстов панел записва на живо същата схема в OpenQASM и Qiskit.
- Вътре има три калкулатора: един, който помни всяко число (до 28 кубита), един свръхбърз за прости вентили (до 4096 кубита) и един за схеми само с няколко разклонения.
- Може да взема решения по средата на изпълнението (измерване, reset, if). Можете да измисляте свои вентили, да добавяте на шега грешки (шум) и да повтаряте всеки резултат със seed.
- Чете файлове OpenQASM 2.0 и 3.0 и записва в OpenQASM 3.0 или Qiskit.
- Комуникира с IBM Quantum: отворете схемата си в IBM Composer или я изпратете до истинска машина на IBM с ключа на собствения си акаунт.
- Говори 8 езика: румънски, английски, френски, немски, испански, италиански, португалски, унгарски.
- Работи на Windows, macOS и Linux. Вътре има един проект на Rust с четири части: ядро, прозорец, команден ред и връзка с IBM.

> **ELI5 — на един дъх:** Цветни блокове, три калкулатора, 8 езика, работи на всеки компютър.

## Физически ограничения

Всеки допълнителен кубит удвоява работата, като тетрадка, в която всеки нов кубит удвоява страниците. 24 кубита изискват около 256 MiB, 28 кубита около 4 GiB. След това работят само прости шаблони. Група от 1000 кубита, които всички са съгласни (GHZ), се изпълнява мигновено; случайна схема от 1000 кубита е невъзможна за всеки обикновен компютър.

> **ELI5 — на един дъх:** Повече кубити означава много повече работа. Простите шаблони могат да бъдат огромни; разхвърляните не могат.

## Бърз старт

Най-лесно: изтеглете програмата (вижте Изтегляне) и щракнете два пъти върху cuantor-gui. За да я компилирате сами с актуален набор от инструменти на Rust:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — на един дъх:** Изтеглете, щракнете два пъти върху cuantor-gui, играйте.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: в CUANTOR натиснете „Open in IBM Composer“. Записва се файл .qasm. В Composer на IBM изберете File → Upload .qasm file.
- Истинска машина: сложете своя ключ за IBM, инстанцията (CRN) и името на машината в IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN и IBM_QUANTUM_BACKEND (или в ~/.config/cuantor/ibm.json), след това изпълнете `cuantor ibm run circuit.qasm --backend NAME`. Ключът никога не напуска вашия компютър, освен за да стигне до IBM.

> Честно предупреждение: тази част още не е изпробвана на истинска машина на IBM, а само на сървър на шега и спрямо вградения симулатор. Може да са нужни малки поправки. Схеми с reset или if не могат да бъдат изпратени.

> **ELI5 — на един дъх:** Можете да изпратите схемата си до уебсайта на IBM или до истинска машина на IBM. Истинската машина още не сме изпробвали.

## Качество и одит

Преди версия 0.2.1 се опитахме с всички сили да счупим програмата: 59 автоматични теста, случайни безсмислени входни данни, схеми, направени да изядат цялата памет, невъзможни ъгли, трите калкулатора, проверени един срещу друг, и фалшиви отговори на IBM, които лъжат. Намерихме и поправихме 7 грешки (вижте дневника на промените).

> **ELI5 — на един дъх:** Опитахме се с всички сили да я счупим, намерихме 7 грешки и ги поправихме.

[Дневник на промените](CHANGELOG.md)

## Изтегляне

Програмите за Windows, macOS (чип Apple и Intel) и Linux са прикачени към всяко издание. Изберете своята по-долу.

**[Последно издание](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Ръководство за потребителя (PDF)

Обяснено, сякаш сте на 10 години, с мъничко резюме за петгодишно дете след всяка глава. Същото ръководство на 8 езика.

**[Изтеглете ръководството (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Всички езици: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — на един дъх:** Изберете своя компютър, изтеглете, готово. Ръководството е PDF.

## Лиценз

Още не е зададен лиценз (по избор на автора).

---
Създадено с Claude. Само симулация: не се претендира за квантово предимство.
