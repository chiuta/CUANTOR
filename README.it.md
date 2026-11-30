# CUANTOR

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · **Italiano** · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

> Un simulatore di computer quantistico per il tuo desktop: da 5 a 1000 qubit, con un’interfaccia in stile IBM Quantum Composer.

**È un computer quantistico finto dentro il tuo computer: matematica esatta, ma non hardware quantistico reale.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — in un respiro:** CUANTOR è un computer quantistico giocattolo sul tuo schermo. Clicchi su blocchi colorati, premi Run e vedi la risposta. È finto, non quello vero.

## Cosa fa

- Una lavagna da disegno come il Composer di IBM: scegli blocchi colorati (porte), mettili sulle linee (qubit) e guarda barre e una sfera mostrare cosa succede. Un pannello di testo scrive in tempo reale lo stesso circuito in OpenQASM e Qiskit.
- Tre calcolatori all’interno: uno che ricorda ogni numero (fino a 28 qubit), uno velocissimo per le porte semplici (fino a 4096 qubit) e uno per circuiti con solo poche ramificazioni.
- Può decidere a metà esecuzione (misura, reset, if). Puoi inventare le tue porte, aggiungere errori finti (rumore) e ripetere qualsiasi risultato con un seed.
- Legge file OpenQASM 2.0 e 3.0 e salva in OpenQASM 3.0 o Qiskit.
- Dialoga con IBM Quantum: apri il tuo circuito in IBM Composer, oppure invialo a una vera macchina IBM con la chiave del tuo account.
- Parla 8 lingue: rumeno, inglese, francese, tedesco, spagnolo, italiano, portoghese, ungherese.
- Funziona su Windows, macOS e Linux. All’interno c’è un unico progetto Rust con quattro parti: nucleo, finestra, riga di comando e collegamento IBM.

> **ELI5 — in un respiro:** Blocchi colorati, tre calcolatori, 8 lingue, funziona su ogni computer.

## Limiti fisici

Ogni qubit in più raddoppia il lavoro, come un quaderno in cui ogni nuovo qubit raddoppia le pagine. 24 qubit richiedono circa 256 MiB, 28 qubit circa 4 GiB. Oltre, funzionano solo gli schemi semplici. Un gruppo di 1000 qubit che sono tutti d’accordo (GHZ) viene eseguito all’istante; un circuito casuale di 1000 qubit è impossibile per qualsiasi computer normale.

> **ELI5 — in un respiro:** Più qubit significa molto più lavoro. Gli schemi semplici possono essere enormi; quelli disordinati no.

## Avvio rapido

Il modo più semplice: scarica il programma (vedi Download) e fai doppio clic su cuantor-gui. Per compilarlo da solo con una toolchain Rust recente:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — in un respiro:** Scarica, fai doppio clic su cuantor-gui, gioca.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: in CUANTOR premi «Open in IBM Composer». Viene salvato un file .qasm. Nel Composer di IBM scegli File → Upload .qasm file.
- Una macchina reale: inserisci la tua chiave IBM, l’istanza (CRN) e il nome della macchina in IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN e IBM_QUANTUM_BACKEND (o in ~/.config/cuantor/ibm.json), poi esegui `cuantor ibm run circuit.qasm --backend NAME`. La chiave non lascia mai il tuo computer, se non per andare a IBM.

> Avvertenza onesta: questa parte non è ancora stata provata su una vera macchina IBM, solo su un server finto e con il simulatore integrato. Potrebbero servire piccole correzioni. I circuiti con reset o if non possono essere inviati.

> **ELI5 — in un respiro:** Puoi inviare il tuo circuito al sito di IBM o a una vera macchina IBM. La macchina reale non l’abbiamo ancora provata.

## Qualità e audit

Prima della versione 0.2.1 abbiamo fatto di tutto per rompere il programma: 59 test automatici, input casuali senza senso, circuiti fatti per divorare tutta la memoria, angoli impossibili, i tre calcolatori verificati l’uno contro l’altro e false risposte di IBM che mentono. Abbiamo trovato e corretto 7 bug (vedi il registro delle modifiche).

> **ELI5 — in un respiro:** Abbiamo fatto di tutto per romperlo, trovato 7 bug e li abbiamo corretti.

[Registro delle modifiche](CHANGELOG.md)

## Download

I programmi per Windows, macOS (chip Apple e Intel) e Linux sono allegati a ogni versione. Scegli il tuo qui sotto.

**[Ultima versione](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Guida per l’utente (PDF)

Spiegata come se avessi 10 anni, con un piccolissimo riassunto per un bambino di 5 anni dopo ogni capitolo. La stessa guida in 8 lingue.

**[Scarica la guida (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Tutte le lingue: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — in un respiro:** Scegli il tuo computer, scarica, fatto. La guida è un PDF.

## Licenza

Non è ancora stata impostata alcuna licenza (scelta dell’autore).

---
Costruito con Claude. Solo simulazione: non si rivendica alcun vantaggio quantistico.
