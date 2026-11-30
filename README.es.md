# CUANTOR

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · **Español** · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

> Un simulador de ordenador cuántico para tu escritorio: de 5 a 1000 cúbits, con una interfaz al estilo de IBM Quantum Composer.

**Es un ordenador cuántico de mentira dentro de tu ordenador: matemáticas exactas, pero no hardware cuántico real.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — de un tirón:** CUANTOR es un ordenador cuántico de juguete en tu pantalla. Haces clic en bloques de colores, pulsas Run y ves la respuesta. Es de mentira, no el de verdad.

## Qué hace

- Un tablero de dibujo como el Composer de IBM: elige bloques de colores (puertas), colócalos en líneas (cúbits) y mira cómo unas barras y una bola muestran lo que ocurre. Un panel de texto escribe en directo el mismo circuito en OpenQASM y Qiskit.
- Tres calculadoras por dentro: una que recuerda cada número (hasta 28 cúbits), una superrápida para puertas simples (hasta 4096 cúbits) y una para circuitos con solo unas pocas ramas.
- Puede decidir en mitad de una ejecución (medir, reset, if). Puedes inventar tus propias puertas, añadir errores de mentira (ruido) y repetir cualquier resultado con una semilla (seed).
- Lee archivos OpenQASM 2.0 y 3.0 y guarda en OpenQASM 3.0 o Qiskit.
- Se comunica con IBM Quantum: abre tu circuito en IBM Composer, o envíalo a una máquina IBM real con la clave de tu propia cuenta.
- Habla 8 idiomas: rumano, inglés, francés, alemán, español, italiano, portugués, húngaro.
- Funciona en Windows, macOS y Linux. Por dentro es un único proyecto Rust con cuatro partes: núcleo, ventana, línea de comandos y enlace con IBM.

> **ELI5 — de un tirón:** Bloques de colores, tres calculadoras, 8 idiomas, funciona en todos los ordenadores.

## Límites físicos

Cada cúbit adicional duplica el trabajo, como un cuaderno en el que cada cúbit nuevo duplica las páginas. 24 cúbits necesitan unos 256 MiB, 28 cúbits unos 4 GiB. Después, solo funcionan los patrones simples. Un grupo de 1000 cúbits que están todos de acuerdo (GHZ) se ejecuta al instante; un circuito aleatorio de 1000 cúbits es imposible para cualquier ordenador normal.

> **ELI5 — de un tirón:** Más cúbits significa mucho más trabajo. Los patrones simples pueden ser enormes; los desordenados no.

## Inicio rápido

Lo más fácil: descarga el programa (véase Descarga) y haz doble clic en cuantor-gui. Para compilarlo tú mismo con una cadena de herramientas de Rust actual:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — de un tirón:** Descarga, haz doble clic en cuantor-gui, juega.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: en CUANTOR pulsa «Open in IBM Composer». Se guarda un archivo .qasm. En el Composer de IBM elige File → Upload .qasm file.
- Una máquina real: pon tu clave de IBM, la instancia (CRN) y el nombre de la máquina en IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN e IBM_QUANTUM_BACKEND (o en ~/.config/cuantor/ibm.json), y luego ejecuta `cuantor ibm run circuit.qasm --backend NAME`. La clave nunca sale de tu ordenador, salvo para ir a IBM.

> Aviso honesto: esta parte aún no se ha probado en una máquina IBM real, solo en un servidor de mentira y frente al simulador integrado. Pueden hacer falta pequeñas correcciones. Los circuitos con reset o if no se pueden enviar.

> **ELI5 — de un tirón:** Puedes enviar tu circuito al sitio web de IBM o a una máquina IBM real. Todavía no hemos probado la máquina real.

## Calidad y auditoría

Antes de la versión 0.2.1 intentamos romper el programa con todas nuestras fuerzas: 59 pruebas automáticas, entradas aleatorias sin sentido, circuitos hechos para devorar toda la memoria, ángulos imposibles, las tres calculadoras comprobadas entre sí y respuestas falsas de IBM que mienten. Encontramos y corregimos 7 errores (véase el registro de cambios).

> **ELI5 — de un tirón:** Intentamos romperlo con todas nuestras fuerzas, encontramos 7 errores y los corregimos.

[Registro de cambios](CHANGELOG.md)

## Descarga

Los programas para Windows, macOS (chip Apple e Intel) y Linux se adjuntan a cada versión. Elige el tuyo a continuación.

**[Última versión](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Guía del usuario (PDF)

Explicada como si tuvieras 10 años, con un resumen minúsculo para un niño de 5 años después de cada capítulo. La misma guía en 8 idiomas.

**[Descargar la guía (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Todos los idiomas: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — de un tirón:** Elige tu ordenador, descarga, listo. La guía es un PDF.

## Licencia

Todavía no se ha establecido ninguna licencia (decisión del autor).

---
Construido con Claude. Solo simulación: no se reclama ninguna ventaja cuántica.
