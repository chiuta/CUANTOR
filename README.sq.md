# CUANTOR

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · **Shqip** · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

> Një simulator kompjuteri kuantik për desktopin tuaj: nga 5 deri në 1000 kubite, me ndërfaqe në stilin e IBM Quantum Composer.

**Është një kompjuter kuantik i shtirë brenda kompjuterit tuaj: matematikë e saktë, por jo harduer i vërtetë kuantik.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — me një frymë:** CUANTOR është një kompjuter kuantik lodër në ekranin tuaj. Klikoni blloqe me ngjyra, shtypni Run dhe shihni përgjigjen. Është i shtirë, jo i vërtetë.

## Çfarë bën

- Një tavolinë vizatimi si Composer i IBM-së: zgjidhni blloqe me ngjyra (porta), i vendosni mbi vija (kubite) dhe shihni si shufrat dhe një top tregojnë çfarë ndodh. Një panel teksti shkruan të njëjtin qark në OpenQASM dhe Qiskit, drejtpërdrejt.
- Tri kalkulatorë brenda: njëri që kujton çdo numër (deri në 28 kubite), njëri super i shpejtë për porta të thjeshta (deri në 4096 kubite) dhe njëri për qarqe me vetëm disa degëzime.
- Mund të vendosë në mes të një ekzekutimi (measure, reset, if). Mund të shpikni porta tuajat, të shtoni gabime të shtira (zhurmë) dhe të përsërisni çdo rezultat me një seed.
- Lexon skedarë OpenQASM 2.0 dhe 3.0 dhe ruan në OpenQASM 3.0 ose Qiskit.
- Komunikon me IBM Quantum: hapeni qarkun tuaj në IBM Composer, ose dërgojeni te një makinë e vërtetë IBM me çelësin e llogarisë suaj.
- Flet 8 gjuhë: rumanisht, anglisht, frëngjisht, gjermanisht, spanjisht, italisht, portugalisht, hungarisht.
- Funksionon në Windows, macOS dhe Linux. Brenda është një projekt Rust me katër pjesë: bërthama, dritarja, linja e komandave dhe lidhja me IBM.

> **ELI5 — me një frymë:** Blloqe me ngjyra, tri kalkulatorë, 8 gjuhë, funksionon në çdo kompjuter.

## Kufij fizikë

Çdo kubit shtesë e dyfishon punën, si një fletore ku çdo kubit i ri dyfishon faqet. 24 kubite kërkojnë rreth 256 MiB, 28 kubite rreth 4 GiB. Pas kësaj funksionojnë vetëm modelet e thjeshta. Një grup prej 1000 kubitesh që pajtohen të gjithë (GHZ) ekzekutohet menjëherë; një qark i rastësishëm me 1000 kubite është i pamundur për çdo kompjuter të zakonshëm.

> **ELI5 — me një frymë:** Më shumë kubite do të thotë shumë më tepër punë. Modelet e thjeshta mund të jenë të mëdha; ato të çrregullta jo.

## Nisje e shpejtë

Më e lehta: shkarkoni programin (shihni Shkarkim) dhe klikoni dy herë cuantor-gui. Për ta ndërtuar vetë me një paketë mjetesh Rust të tanishme:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — me një frymë:** Shkarkoni, klikoni dy herë cuantor-gui, luani.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: në CUANTOR shtypni “Open in IBM Composer”. Ruhet një skedar .qasm. Në Composer të IBM-së zgjidhni File → Upload .qasm file.
- Një makinë e vërtetë: vendosni çelësin tuaj IBM, instancën (CRN) dhe emrin e makinës te IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN dhe IBM_QUANTUM_BACKEND (ose te ~/.config/cuantor/ibm.json), pastaj ekzekutoni `cuantor ibm run circuit.qasm --backend NAME`. Çelësi nuk del kurrë nga kompjuteri juaj, përveçse për të shkuar te IBM.

> Paralajmërim i sinqertë: kjo pjesë nuk është provuar ende në një makinë të vërtetë IBM, vetëm në një server të shtirë dhe ndaj simulatorit të brendshëm. Mund të nevojiten rregullime të vogla. Qarqet me reset ose if nuk mund të dërgohen.

> **ELI5 — me një frymë:** Mund ta dërgoni qarkun tuaj te faqja e IBM-së ose te një makinë e vërtetë IBM. Makinën e vërtetë nuk e kemi provuar ende.

## Cilësia dhe auditimi

Para versionit 0.2.1 u përpoqëm shumë ta prishnim programin: 59 teste automatike, hyrje të rastësishme plehrash, qarqe të bëra për të ngrënë gjithë kujtesën, kënde të pamundura, tri kalkulatorët e kontrolluar me njëri-tjetrin dhe përgjigje të rreme të IBM-së që gënjejnë. Gjetëm dhe rregulluam 7 gabime (shihni changelog).

> **ELI5 — me një frymë:** U përpoqëm shumë ta prishnim, gjetëm 7 gabime dhe i rregulluam.

[Changelog](CHANGELOG.md)

## Shkarkim

Programet për Windows, macOS (çip Apple dhe Intel) dhe Linux janë bashkëngjitur në çdo version. Zgjidhni tuajin më poshtë.

**[Versioni i fundit](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Udhëzuesi i përdoruesit (PDF)

I shpjeguar sikur të jeni 10 vjeç, me një përmbledhje të vogël për një 5-vjeçar pas çdo kapitulli. I njëjti udhëzues në 8 gjuhë.

**[Shkarkoni udhëzuesin (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Të gjitha gjuhët: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — me një frymë:** Zgjidhni kompjuterin tuaj, shkarkoni, mbaroi. Udhëzuesi është PDF.

## Licenca

Ende nuk është caktuar asnjë licencë (zgjedhje e autorit).

---
Ndërtuar me Claude. Vetëm simulim: nuk pretendohet asnjë avantazh kuantik.
