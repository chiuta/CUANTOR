# CUANTOR

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · **Türkçe** · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

> Masaüstünüz için bir kuantum bilgisayar simülatörü: 5 ile 1000 kübit arası, IBM Quantum Composer tarzı bir arayüzle.

**Bilgisayarınızın içinde sahte bir kuantum bilgisayardır: kesin matematik, ama gerçek kuantum donanımı değil.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — tek solukta:** CUANTOR, ekranınızdaki oyuncak bir kuantum bilgisayardır. Renkli bloklara tıklarsınız, Run'a basarsınız ve yanıtı görürsünüz. Sahtedir, gerçeği değil.

## Ne yapar

- IBM'in Composer'ı gibi bir çizim tahtası: renkli blokları (kapıları) seçin, çizgilere (kübitlere) koyun ve çubukların ile bir topun neler olduğunu göstermesini izleyin. Bir metin paneli aynı devreyi canlı olarak OpenQASM ve Qiskit ile yazar.
- İçinde üç hesaplayıcı: her sayıyı hatırlayan biri (28 kübite kadar), basit kapılar için süper hızlı biri (4096 kübite kadar) ve yalnızca birkaç dalı olan devreler için biri.
- Çalıştırmanın ortasında karar verebilir (ölçüm, reset, if). Kendi kapılarınızı icat edebilir, sahte hatalar (gürültü) ekleyebilir ve herhangi bir sonucu bir seed ile tekrarlayabilirsiniz.
- OpenQASM 2.0 ve 3.0 dosyalarını okur ve OpenQASM 3.0 veya Qiskit olarak kaydeder.
- IBM Quantum ile konuşur: devrenizi IBM Composer'da açın ya da kendi hesap anahtarınızla gerçek bir IBM makinesine gönderin.
- 8 dil konuşur: Rumence, İngilizce, Fransızca, Almanca, İspanyolca, İtalyanca, Portekizce, Macarca.
- Windows, macOS ve Linux üzerinde çalışır. İçinde dört parçalı tek bir Rust projesi vardır: çekirdek, pencere, komut satırı ve IBM bağlantısı.

> **ELI5 — tek solukta:** Renkli bloklar, üç hesaplayıcı, 8 dil, her bilgisayarda çalışır.

## Fiziksel sınırlar

Her ek kübit işi ikiye katlar; her yeni kübitin sayfaları ikiye katladığı bir defter gibi. 24 kübit yaklaşık 256 MiB, 28 kübit yaklaşık 4 GiB gerektirir. Bundan sonra yalnızca basit desenler çalışır. Hepsi aynı fikirde olan 1000 kübitlik bir grup (GHZ) anında çalışır; rastgele bir 1000 kübitlik devre ise herhangi bir normal bilgisayar için imkânsızdır.

> **ELI5 — tek solukta:** Daha çok kübit çok daha fazla iş demektir. Basit desenler devasa olabilir; dağınık olanlar olamaz.

## Hızlı başlangıç

En kolayı: programı indirin (bkz. İndirme) ve cuantor-gui'ye çift tıklayın. Güncel bir Rust araç zinciriyle kendiniz derlemek için:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — tek solukta:** İndirin, cuantor-gui'ye çift tıklayın, oynayın.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: CUANTOR'da “Open in IBM Composer”a basın. Bir .qasm dosyası kaydedilir. IBM'in Composer'ında File → Upload .qasm file seçin.
- Gerçek bir makine: IBM anahtarınızı, örneği (CRN) ve makine adını IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN ve IBM_QUANTUM_BACKEND içine (veya ~/.config/cuantor/ibm.json içine) yazın, ardından `cuantor ibm run circuit.qasm --backend NAME` komutunu çalıştırın. Anahtar, IBM'e gitmek dışında bilgisayarınızdan asla çıkmaz.

> Dürüst uyarı: bu bölüm henüz gerçek bir IBM makinesinde denenmedi; yalnızca sahte bir sunucuda ve yerleşik simülatöre karşı denendi. Küçük düzeltmeler gerekebilir. reset veya if içeren devreler gönderilemez.

> **ELI5 — tek solukta:** Devrenizi IBM'in web sitesine ya da gerçek bir IBM makinesine gönderebilirsiniz. Gerçek makineyi henüz denemedik.

## Kalite ve denetim

0.2.1 sürümünden önce programı bozmak için çok uğraştık: 59 otomatik test, rastgele anlamsız girdiler, tüm belleği yemek için yapılmış devreler, imkânsız açılar, birbirine karşı kontrol edilen üç hesaplayıcı ve yalan söyleyen sahte IBM yanıtları. 7 hata bulduk ve düzelttik (bkz. değişiklik günlüğü).

> **ELI5 — tek solukta:** Bozmak için çok uğraştık, 7 hata bulduk ve düzelttik.

[Değişiklik günlüğü](CHANGELOG.md)

## İndirme

Windows, macOS (Apple çipi ve Intel) ve Linux için programlar her sürüme eklenir. Aşağıdan kendinizinkini seçin.

**[Son sürüm](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Kullanım kılavuzu (PDF)

10 yaşındaymışsınız gibi anlatılmış, her bölümden sonra 5 yaşındakiler için küçük bir özetle. Aynı kılavuz 8 dilde.

**[Kılavuzu indir (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Tüm diller: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — tek solukta:** Bilgisayarınızı seçin, indirin, bitti. Kılavuz bir PDF'dir.

## Lisans

Henüz bir lisans belirlenmedi (yazarın tercihi).

---
Claude ile yapıldı. Yalnızca simülasyon: hiçbir kuantum üstünlüğü iddia edilmez.
