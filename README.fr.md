# CUANTOR

[English](README.md) · [Română](README.ro.md) · **Français** · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

> Un simulateur d’ordinateur quantique pour votre bureau : de 5 à 1000 qubits, avec une interface dans le style d’IBM Quantum Composer.

**C’est un ordinateur quantique pour de faux à l’intérieur de votre ordinateur : des mathématiques exactes, mais pas un vrai matériel quantique.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — en un souffle :** CUANTOR est un ordinateur quantique jouet sur votre écran. Vous cliquez sur des blocs colorés, vous appuyez sur Run, et vous voyez la réponse. C’est pour de faux, pas le vrai.

## Ce qu’il fait

- Une planche à dessin comme le Composer d’IBM : choisissez des blocs colorés (portes), posez-les sur des lignes (qubits) et regardez des barres et une boule montrer ce qui se passe. Un panneau de texte écrit en direct le même circuit en OpenQASM et en Qiskit.
- Trois calculateurs à l’intérieur : un qui retient chaque nombre (jusqu’à 28 qubits), un ultra-rapide pour les portes simples (jusqu’à 4096 qubits) et un pour les circuits avec seulement quelques branches.
- Il peut décider en cours d’exécution (mesure, reset, if). Vous pouvez inventer vos propres portes, ajouter de fausses erreurs (bruit) et répéter n’importe quel résultat avec une graine (seed).
- Il lit les fichiers OpenQASM 2.0 et 3.0 et enregistre en OpenQASM 3.0 ou en Qiskit.
- Il dialogue avec IBM Quantum : ouvrez votre circuit dans IBM Composer, ou envoyez-le à une vraie machine IBM avec la clé de votre propre compte.
- Il parle 8 langues : roumain, anglais, français, allemand, espagnol, italien, portugais, hongrois.
- Il fonctionne sous Windows, macOS et Linux. À l’intérieur, un seul projet Rust en quatre parties : noyau, fenêtre, ligne de commande et lien IBM.

> **ELI5 — en un souffle :** Des blocs colorés, trois calculateurs, 8 langues, fonctionne sur tous les ordinateurs.

## Limites physiques

Chaque qubit supplémentaire double le travail, comme un cahier où chaque nouveau qubit double le nombre de pages. 24 qubits demandent environ 256 MiB, 28 qubits environ 4 GiB. Au-delà, seuls les motifs simples fonctionnent. Un groupe de 1000 qubits qui sont tous d’accord (GHZ) s’exécute instantanément ; un circuit aléatoire de 1000 qubits est impossible pour n’importe quel ordinateur ordinaire.

> **ELI5 — en un souffle :** Plus de qubits, c’est beaucoup plus de travail. Les motifs simples peuvent être énormes ; les motifs désordonnés, non.

## Démarrage rapide

Le plus simple : téléchargez le programme (voir Téléchargement) et double-cliquez sur cuantor-gui. Pour le compiler vous-même avec une chaîne d’outils Rust récente :

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — en un souffle :** Téléchargez, double-cliquez sur cuantor-gui, jouez.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer : dans CUANTOR, appuyez sur « Open in IBM Composer ». Un fichier .qasm est enregistré. Dans le Composer d’IBM, choisissez File → Upload .qasm file.
- Une vraie machine : placez votre clé IBM, l’instance (CRN) et le nom de la machine dans IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN et IBM_QUANTUM_BACKEND (ou dans ~/.config/cuantor/ibm.json), puis lancez `cuantor ibm run circuit.qasm --backend NAME`. La clé ne quitte jamais votre ordinateur, sauf pour aller chez IBM.

> Avertissement honnête : cette partie n’a pas encore été essayée sur une vraie machine IBM, seulement sur un faux serveur et face au simulateur intégré. De petites corrections peuvent être nécessaires. Les circuits avec reset ou if ne peuvent pas être envoyés.

> **ELI5 — en un souffle :** Vous pouvez envoyer votre circuit au site web d’IBM ou à une vraie machine IBM. Nous n’avons pas encore essayé la vraie machine.

## Qualité et audit

Avant la version 0.2.1, nous avons tout fait pour casser le programme : 59 tests automatiques, entrées aléatoires absurdes, circuits conçus pour engloutir toute la mémoire, angles impossibles, les trois calculateurs vérifiés les uns contre les autres, et de fausses réponses d’IBM qui mentent. Nous avons trouvé et corrigé 7 bogues (voir le journal des modifications).

> **ELI5 — en un souffle :** Nous avons tout fait pour le casser, trouvé 7 bogues et les avons corrigés.

[Journal des modifications](CHANGELOG.md)

## Téléchargement

Des programmes pour Windows, macOS (puce Apple et Intel) et Linux sont joints à chaque version. Choisissez le vôtre ci-dessous.

**[Dernière version](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Guide de l’utilisateur (PDF)

Expliqué comme si vous aviez 10 ans, avec un tout petit résumé pour un enfant de 5 ans après chaque chapitre. Le même guide en 8 langues.

**[Télécharger le guide (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Toutes les langues : [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — en un souffle :** Choisissez votre ordinateur, téléchargez, c’est fait. Le guide est un PDF.

## Licence

Aucune licence n’a encore été définie (au choix de l’auteur).

---
Construit avec Claude. Simulation uniquement : aucun avantage quantique n’est revendiqué.
