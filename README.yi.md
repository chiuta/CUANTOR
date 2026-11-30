# CUANTOR

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · **ייִדיש** · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

> אַ סימולאַטאָר פֿון אַ קוואַנטן־קאָמפּיוטער פֿאַר אײַער דעסקטאָפּ: פֿון 5 ביז 1000 qubit, מיט אַן אינטערפֿייס אין IBM Quantum Composer־סטײַל.

**דאָס איז אַ געמאַכטער קוואַנטן־קאָמפּיוטער אין אײַער קאָמפּיוטער: גענויע מאַטעמאַטיק, אָבער נישט פֿאַקטישע קוואַנטן־אַפּאַראַטור.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — אין איין אָטעם:** CUANTOR איז אַ שפּילצייג־קוואַנטן־קאָמפּיוטער אױף אײַער עקראַן. איר דריקט פֿאַרביקע בלאָקן, דריקט Run, און זעט די ענטפֿער. עס איז געמאַכט, נישט דאָס עכטע.

## װאָס עס טוט

- אַ צײכנברעט װי IBM׳ס Composer: איר קלײַבט אױס פֿאַרביקע בלאָקן (גייטס), לײגט זײ אױף שורות (qubit), און קוקט װי באַלקן און אַ באַל װײַזן װאָס עס טוט זיך. אַ טעקסט־פּאַנעל שרײַבט דאָס זעלבע קרײַז אין OpenQASM און Qiskit, לעבעדיק.
- דרײַ רעכענמאַשינען אינעם: איינע װאָס געדענקט יעדע צאָל (ביז 28 qubit), איינע זײער שנעלע פֿאַר פּשוטע גייטס (ביז 4096 qubit), און איינע פֿאַר קרײַזן מיט בלױז אַ פּאָר צװײַגן.
- עס קען באַשליסן אין מיטן אַ לױף (measure, reset, if). איר קענט אױפֿפֿינען אײגענע גייטס, צולײגן געמאַכטע גרײַזן (ראַש), און איבערחזרן יעדן רעזולטאַט מיט אַ seed.
- עס לײענט OpenQASM 2.0 און 3.0 טעקעס און היט אױף אין OpenQASM 3.0 אָדער Qiskit.
- עס רעדט מיט IBM Quantum: עפֿנט אײַער קרײַז אין IBM Composer, אָדער שיקט עס צו אַן עכטער IBM־מאַשין מיט אײַער אײגענעם קאָנטאָ־שליסל.
- עס רעדט 8 שפּראַכן: רומעניש, ענגליש, פֿראַנצײזיש, דײַטש, שפּאַניש, איטאַליעניש, פּאָרטוגעזיש, אונגעריש.
- עס לױפֿט אױף Windows, macOS און Linux. אינעװײניק איז איין Rust־פּראָיעקט מיט פֿיר טײלן: קערן, פֿענצטער, באַפֿעל־שורה און IBM־פֿאַרבינדונג.

> **ELI5 — אין איין אָטעם:** פֿאַרביקע בלאָקן, דרײַ רעכענמאַשינען, 8 שפּראַכן, אַרבעט אױף יעדן קאָמפּיוטער.

## פֿיזישע גרענעצן

יעדער נאָך אַ qubit פֿאַרדאָפּלט די אַרבעט, װי אַ העפֿט װאָס יעדער נײַער qubit פֿאַרדאָפּלט די זײַטלעך. 24 qubit דאַרפֿן אַרום 256 MiB, 28 qubit אַרום 4 GiB. דערנאָך אַרבעטן נאָר פּשוטע מוסטערן. אַ גרופּע פֿון 1000 qubit װאָס שטימען אַלע איבערײין (GHZ) לױפֿט תּיכּף; אַ טראַפֿיק קרײַז פֿון 1000 qubit איז אוממעגלעך פֿאַר יעדן געװײנטלעכן קאָמפּיוטער.

> **ELI5 — אין איין אָטעם:** מער qubit מײנט פֿיל מער אַרבעט. פּשוטע מוסטערן קענען זײַן ריזיק; פֿאַרמישטע נישט.

## שנעלער אָנהײב

דאָס לײַכטסטע: לאָדט אַראָפּ דאָס פּראָגראַם (זעט Download) און דריקט צװײ מאָל אױף cuantor-gui. כּדי עס אַליין אױפֿצובױען מיט אַ הײַנטיקן Rust־געצײגקאַסטן:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — אין איין אָטעם:** לאָדט אַראָפּ, דריקט צװײ מאָל אױף cuantor-gui, שפּילט.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: אין CUANTOR דריקט «Open in IBM Composer». עס היט אױף אַ .qasm־טעקע. אין IBM׳ס Composer קלײַבט אױס File → Upload .qasm file.
- אַן עכטע מאַשין: שטעלט אײַער IBM־שליסל, instance (CRN) און דעם נאָמען פֿון דער מאַשין אין IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN און IBM_QUANTUM_BACKEND (אָדער אין ~/.config/cuantor/ibm.json), דערנאָך לאָזט לױפֿן `cuantor ibm run circuit.qasm --backend NAME`. דער שליסל גײט קײנמאָל נישט אַרױס פֿון אײַער קאָמפּיוטער אַחוץ צו גײן צו IBM.

> אָפֿענע װאָרענונג: דער טײל איז נאָך נישט פּרובירט געװאָרן אױף אַן עכטער IBM־מאַשין, נאָר אױף אַ געמאַכטן סערװער און קעגן דעם אײַנגעבױטן סימולאַטאָר. עס קענען זײַן נײטיק קלײנע פֿאַרריכטונגען. קרײַזן מיט reset אָדער if קענען נישט געשיקט װערן.

> **ELI5 — אין איין אָטעם:** איר קענט שיקן אײַער קרײַז צו IBM׳ס װעבזײַטל אָדער צו אַן עכטער IBM־מאַשין. די עכטע מאַשין האָבן מיר נאָך נישט פּרובירט.

## קװאַליטעט און אױדיט

פֿאַר װערסיע 0.2.1 האָבן מיר שװער געפּרוּװט צעברעכן דאָס פּראָגראַם: 59 אױטאָמאַטישע טעסטן, טראַפֿיקע מיסט אַלס אַרײַנגאַנג, קרײַזן געמאַכט אױפֿצעסן די גאַנצע זכּרון, אוממעגלעכע װינקלען, די דרײַ רעכענמאַשינען געפּרוּװט איינע קעגן דער אַנדערער, און פֿאַלשע IBM־ענטפֿערס װאָס לײגן. מיר האָבן געפֿונען און פֿאַרריכט 7 באַגס (זעט דעם changelog).

> **ELI5 — אין איין אָטעם:** מיר האָבן שװער געפּרוּװט עס צעברעכן, געפֿונען 7 באַגס און זײ פֿאַרריכט.

[Changelog](CHANGELOG.md)

## אַראָפּלאָדן

פּראָגראַמען פֿאַר Windows, macOS (Apple־טשיפּ און Intel) און Linux זײַנען צוגעלײגט צו יעדער װערסיע. קלײַבט אױס אײַערס אונטן.

**[לעצטע װערסיע](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### באַניצער־פֿירער (PDF)

דערקלערט װי איר זײַט 10 יאָר אַלט, מיט אַ קלײן סך־הכּל פֿאַר אַ 5־יאָריקן נאָך יעדן קאַפּיטל. דער זעלביקער פֿירער אין 8 שפּראַכן.

**[לאָדט אַראָפּ דעם פֿירער (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · אַלע שפּראַכן: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — אין איין אָטעם:** קלײַבט אױס אײַער קאָמפּיוטער, לאָדט אַראָפּ, פֿאַרטיק. דער פֿירער איז אַ PDF.

## לײצענץ

נאָך נישט באַשטימט קײן לײצענץ (דער אױטאָרס װאַל).

---
געמאַכט מיט Claude. נאָר סימולאַציע: קײן קוואַנטן־פֿאָרטײל װערט נישט באַהױפּט.
