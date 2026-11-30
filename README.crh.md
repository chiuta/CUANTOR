# CUANTOR

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · **Qırımtatarca** · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

> Masaüstüñiz içün kvant kompyuteri simülâtörü: 5-ten 1000 kubitke qadar, IBM Quantum Composer tarzında bir interfeys ile.

**Bu, kompyuteriñizniñ içindeki yalan bir kvant kompyuteridir: aniq matematika, amma kerçek kvant donanımı degil.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — bir nefeste:** CUANTOR, ekranıñızdaki oyuncaq bir kvant kompyuteridir. Renkli bloklarğa basasıñız, Run'ğa basasıñız ve cevapnı köresiñiz. Yalandır, kerçegi degil.

## Ne yapa

- IBM'niñ Composer'ı kibi bir resim tahtası: renkli bloklarnı (qapularnı) saylañız, sıznıqlarğa (kubitlerge) qoyuñız ve çubuqlarnıñ ile bir topnıñ ne olğanını köstermesini közetiñiz. Bir metin paneli aynı devreni canlı olaraq OpenQASM ve Qiskit ile yaza.
- İçinde üç hesaplağıcı: er sanını esinde tutqan bir (28 kubitke qadar), oñay qapular içün pek tez bir (4096 kubitke qadar) ve ancaq azıcıq dalı olğan devreler içün bir.
- Çalıştırmanıñ ortasında qarar bere bile (ölçüv, reset, if). Öz qapuñıznı icat ete bilesiñiz, yalan hatalar (şav) ekley bilesiñiz ve er bir netice seed ile tekrarlay bilesiñiz.
- OpenQASM 2.0 ve 3.0 dosyalarını oquyıp OpenQASM 3.0 yaki Qiskit olaraq saqlay.
- IBM Quantum ile lâf ete: devreñizni IBM Composer'da açıñız yaki öz hesabıñıznıñ açqıçı ile kerçek bir IBM makinesine yiberiñiz.
- 8 tilde lâf ete: rumunca, inglizce, fransızca, almanca, ispanca, italyanca, portugalca, macarca.
- Windows, macOS ve Linux üstünde çalışa. İçinde dört parçalı bir Rust projesi bar: yadro, penceré, komanda satırı ve IBM bağı.

> **ELI5 — bir nefeste:** Renkli bloklar, üç hesaplağıcı, 8 til, er kompyuterde çalışa.

## Fizik sıñırlar

Er ilâve kubit işni eki kere büyüte; er yañı kubit saifelerni eki kere büyütken bir defter kibi. 24 kubit yaqın 256 MiB, 28 kubit yaqın 4 GiB istey. Bundan soñ ancaq oñay nümüneler çalışa. Er biri razı olğan 1000 kubitlik bir topar (GHZ) derhal çalışa; tesadüfiy 1000 kubitlik bir devre ise er adiy kompyuter içün mümkün degil.

> **ELI5 — bir nefeste:** Daa çoq kubit pek çoq iş demek. Oñay nümüneler pek büyük ola bile; tertipsizleri ise yoq.

## Tez başlama

En oñayı: programnı yükleñiz (Yükleme'ge bakıñ) ve cuantor-gui'ge eki kere basıñız. Aqıqiy bir Rust toolchain ile özüñiz derlemek içün:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — bir nefeste:** Yükleñiz, cuantor-gui'ge eki kere basıñız, oynañız.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: CUANTOR'da “Open in IBM Composer”ge basıñız. Bir .qasm dosyası saqlana. IBM'niñ Composer'ında File → Upload .qasm file saylañız.
- Kerçek bir makine: IBM açqıçıñıznı, instansnı (CRN) ve makine adını IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN ve IBM_QUANTUM_BACKEND içine (yaki ~/.config/cuantor/ibm.json içine) yazıñız, soñra `cuantor ibm run circuit.qasm --backend NAME` komandasını çalıştırıñız. Açqıç, IBM'ge barmaq ğayrı kompyuteriñizden asla çıqmay.

> Dürüst ihtar: bu qısım daa kerçek bir IBM makinesinde sınalmadı; ancaq yalan bir serverde ve içine yerleştirilgen simülâtörge qarşı sınaldı. Küçük tüzetmeler kerek ola bile. reset yaki if olğan devreler yiberilmey.

> **ELI5 — bir nefeste:** Devreñizni IBM'niñ web saytına yaki kerçek bir IBM makinesine yibere bilesiñiz. Kerçek makinenı daa sınamadıq.

## Keyfiyet ve denetim

0.2.1 versiyasından evel programnı bozmaq içün pek çalıştıq: 59 avtomatik test, tesadüfiy manasız kirdiler, bütün hafızanı yemek içün yapılğan devreler, mümkün olmağan açılar, biri-birine qarşı tekşerilgen üç hesaplağıcı ve yalan aytqan yalan IBM cevapları. 7 hata tapıp tüzettik (değişiklik jurnalına bakıñ).

> **ELI5 — bir nefeste:** Bozmaq içün pek çalıştıq, 7 hata tapıp tüzettik.

[Değişiklik jurnalı](CHANGELOG.md)

## Yükleme

Windows, macOS (Apple çipi ve Intel) ve Linux içün programlar er versiyağa ekleni. Aşağıdan öziñiznikini saylañız.

**[Soñki versiya](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Qullanıcı qılavuzı (PDF)

10 yaşında kibi añlatılğan, er bölükten soñ 5 yaşındakiler içün küçük bir hulâsa ile. Aynı qılavuz 8 tilde.

**[Qılavuznı yükle (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Bütün tiller: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — bir nefeste:** Kompyuteriñizni saylañız, yükleñiz, bitti. Qılavuz bir PDF'dir.

## Lisenziya

Daa bir lisenziya belgilenmedi (muarririñ tercihi).

---
Claude ile yapıldı. Ancaq simülâsiya: hiçbir kvant üstünligi iddia etilmey.
