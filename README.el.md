# CUANTOR

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · **Ελληνικά** · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

> Ένας προσομοιωτής κβαντικού υπολογιστή για την επιφάνεια εργασίας σας: από 5 έως 1000 qubit, με διεπαφή σε στιλ IBM Quantum Composer.

**Είναι ένας προσποιητός κβαντικός υπολογιστής μέσα στον υπολογιστή σας: ακριβή μαθηματικά, αλλά όχι πραγματικό κβαντικό υλικό.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — με μια ανάσα:** Το CUANTOR είναι ένας παιχνιδιάρικος κβαντικός υπολογιστής στην οθόνη σας. Πατάτε έγχρωμα τουβλάκια, πατάτε Run και βλέπετε την απάντηση. Είναι προσποιητός, όχι αληθινός.

## Τι κάνει

- Ένας πίνακας σχεδίασης όπως το Composer της IBM: διαλέγετε έγχρωμα τουβλάκια (πύλες), τα τοποθετείτε σε γραμμές (qubit) και βλέπετε ράβδους και μια μπάλα να δείχνουν τι συμβαίνει. Ένα πάνελ κειμένου γράφει το ίδιο κύκλωμα σε OpenQASM και Qiskit, ζωντανά.
- Τρεις αριθμομηχανές μέσα του: μία που θυμάται κάθε αριθμό (έως 28 qubit), μία εξαιρετικά γρήγορη για απλές πύλες (έως 4096 qubit) και μία για κυκλώματα με λίγες μόνο διακλαδώσεις.
- Μπορεί να αποφασίζει στη μέση μιας εκτέλεσης (measure, reset, if). Μπορείτε να εφεύρετε τις δικές σας πύλες, να προσθέσετε προσποιητά λάθη (θόρυβο) και να επαναλάβετε οποιοδήποτε αποτέλεσμα με ένα seed.
- Διαβάζει αρχεία OpenQASM 2.0 και 3.0 και αποθηκεύει σε OpenQASM 3.0 ή Qiskit.
- Συνδέεται με το IBM Quantum: ανοίξτε το κύκλωμά σας στο IBM Composer ή στείλτε το σε πραγματική μηχανή της IBM με το δικό σας κλειδί λογαριασμού.
- Μιλά 8 γλώσσες: ρουμανικά, αγγλικά, γαλλικά, γερμανικά, ισπανικά, ιταλικά, πορτογαλικά, ουγγρικά.
- Τρέχει σε Windows, macOS και Linux. Στο εσωτερικό υπάρχει ένα έργο Rust με τέσσερα μέρη: πυρήνας, παράθυρο, γραμμή εντολών και σύνδεση με την IBM.

> **ELI5 — με μια ανάσα:** Έγχρωμα τουβλάκια, τρεις αριθμομηχανές, 8 γλώσσες, δουλεύει σε κάθε υπολογιστή.

## Φυσικά όρια

Κάθε επιπλέον qubit διπλασιάζει τη δουλειά, σαν ένα τετράδιο όπου κάθε νέο qubit διπλασιάζει τις σελίδες. 24 qubit χρειάζονται περίπου 256 MiB, 28 qubit περίπου 4 GiB. Μετά από αυτό, λειτουργούν μόνο απλά μοτίβα. Μια ομάδα 1000 qubit που συμφωνούν όλα (GHZ) τρέχει ακαριαία· ένα τυχαίο κύκλωμα 1000 qubit είναι αδύνατο για οποιονδήποτε συνηθισμένο υπολογιστή.

> **ELI5 — με μια ανάσα:** Περισσότερα qubit σημαίνουν πολύ περισσότερη δουλειά. Τα απλά μοτίβα μπορούν να είναι τεράστια· τα ακατάστατα όχι.

## Γρήγορη εκκίνηση

Το πιο εύκολο: κατεβάστε το πρόγραμμα (δείτε Λήψη) και κάντε διπλό κλικ στο cuantor-gui. Για να το χτίσετε μόνοι σας με μια τρέχουσα εργαλειοθήκη Rust:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — με μια ανάσα:** Κατεβάστε, κάντε διπλό κλικ στο cuantor-gui, παίξτε.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: στο CUANTOR πατήστε «Open in IBM Composer». Αποθηκεύεται ένα αρχείο .qasm. Στο Composer της IBM επιλέξτε File → Upload .qasm file.
- Πραγματική μηχανή: βάλτε το κλειδί σας της IBM, την instance (CRN) και το όνομα της μηχανής στα IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN και IBM_QUANTUM_BACKEND (ή στο ~/.config/cuantor/ibm.json) και μετά τρέξτε `cuantor ibm run circuit.qasm --backend NAME`. Το κλειδί δεν φεύγει ποτέ από τον υπολογιστή σας, παρά μόνο για να πάει στην IBM.

> Ειλικρινής προειδοποίηση: αυτό το τμήμα δεν έχει δοκιμαστεί ακόμη σε πραγματική μηχανή της IBM, μόνο σε προσποιητό διακομιστή και απέναντι στον ενσωματωμένο προσομοιωτή. Ίσως χρειαστούν μικρές διορθώσεις. Κυκλώματα με reset ή if δεν μπορούν να σταλούν.

> **ELI5 — με μια ανάσα:** Μπορείτε να στείλετε το κύκλωμά σας στον ιστότοπο της IBM ή σε πραγματική μηχανή της IBM. Την πραγματική μηχανή δεν την έχουμε δοκιμάσει ακόμη.

## Ποιότητα και έλεγχος

Πριν από την έκδοση 0.2.1 προσπαθήσαμε σκληρά να χαλάσουμε το πρόγραμμα: 59 αυτόματα τεστ, τυχαία σκουπίδια ως είσοδος, κυκλώματα φτιαγμένα για να καταναλώσουν όλη τη μνήμη, αδύνατες γωνίες, τις τρεις αριθμομηχανές ελεγμένες μεταξύ τους και ψεύτικες απαντήσεις της IBM που λένε ψέματα. Βρήκαμε και διορθώσαμε 7 σφάλματα (δείτε το changelog).

> **ELI5 — με μια ανάσα:** Προσπαθήσαμε σκληρά να το χαλάσουμε, βρήκαμε 7 σφάλματα και τα διορθώσαμε.

[Changelog](CHANGELOG.md)

## Λήψη

Προγράμματα για Windows, macOS (τσιπ Apple και Intel) και Linux επισυνάπτονται σε κάθε έκδοση. Διαλέξτε το δικό σας παρακάτω.

**[Τελευταία έκδοση](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Οδηγός χρήσης (PDF)

Εξηγημένος σαν να είστε 10 ετών, με μια μικρή περίληψη για παιδί 5 ετών μετά από κάθε κεφάλαιο. Ο ίδιος οδηγός σε 8 γλώσσες.

**[Κατεβάστε τον οδηγό (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Όλες οι γλώσσες: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — με μια ανάσα:** Διαλέξτε τον υπολογιστή σας, κατεβάστε, έτοιμο. Ο οδηγός είναι ένα PDF.

## Άδεια χρήσης

Δεν έχει οριστεί ακόμη άδεια χρήσης (επιλογή του συγγραφέα).

---
Φτιάχτηκε με το Claude. Μόνο προσομοίωση: δεν διεκδικείται κβαντικό πλεονέκτημα.
