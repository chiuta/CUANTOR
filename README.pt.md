# CUANTOR

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · **Português** · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

> Um simulador de computador quântico para o seu ambiente de trabalho: de 5 a 1000 qubits, com uma interface ao estilo do IBM Quantum Composer.

**É um computador quântico de faz de conta dentro do seu computador: matemática exata, mas não hardware quântico real.**

[Română](docs/README.ro.md) · [English](README.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português](docs/README.pt.md) · [Magyar](docs/README.hu.md)

> **ELI5 — num fôlego:** O CUANTOR é um computador quântico de brincar no seu ecrã. Clica em blocos coloridos, prime Run e vê a resposta. É de faz de conta, não o verdadeiro.

## O que faz

- Uma prancheta de desenho como o Composer da IBM: escolha blocos coloridos (portas), coloque-os em linhas (qubits) e veja barras e uma bola mostrarem o que acontece. Um painel de texto escreve em direto o mesmo circuito em OpenQASM e Qiskit.
- Três calculadoras lá dentro: uma que memoriza cada número (até 28 qubits), uma superrápida para portas simples (até 4096 qubits) e uma para circuitos com apenas alguns ramos.
- Pode decidir a meio de uma execução (medir, reset, if). Pode inventar as suas próprias portas, acrescentar erros de faz de conta (ruído) e repetir qualquer resultado com uma semente (seed).
- Lê ficheiros OpenQASM 2.0 e 3.0 e guarda em OpenQASM 3.0 ou Qiskit.
- Comunica com o IBM Quantum: abra o seu circuito no IBM Composer ou envie-o para uma máquina IBM real com a chave da sua própria conta.
- Fala 8 línguas: romeno, inglês, francês, alemão, espanhol, italiano, português, húngaro.
- Funciona em Windows, macOS e Linux. Por dentro é um único projeto Rust com quatro partes: núcleo, janela, linha de comandos e ligação à IBM.

> **ELI5 — num fôlego:** Blocos coloridos, três calculadoras, 8 línguas, funciona em todos os computadores.

## Limites físicos

Cada qubit adicional duplica o trabalho, como um caderno em que cada novo qubit duplica as páginas. 24 qubits precisam de cerca de 256 MiB, 28 qubits de cerca de 4 GiB. Depois disso, só funcionam padrões simples. Um grupo de 1000 qubits que estão todos de acordo (GHZ) corre instantaneamente; um circuito aleatório de 1000 qubits é impossível para qualquer computador normal.

> **ELI5 — num fôlego:** Mais qubits significa muito mais trabalho. Os padrões simples podem ser enormes; os desordenados não.

## Início rápido

O mais fácil: descarregue o programa (veja Transferência) e faça duplo clique em cuantor-gui. Para o compilar você mesmo com uma cadeia de ferramentas Rust atual:

```
git clone <repo-url> cuantor && cd cuantor
cargo run --release -p cuantor-gui
cargo run --release -p cuantor-cli -- example Bell
cargo run --release -p cuantor-cli -- ghz 1000 --shots 8
cargo test --workspace --release
```

> **ELI5 — num fôlego:** Descarregue, faça duplo clique em cuantor-gui, divirta-se.

## IBM Quantum (quantum.cloud.ibm.com)

- Composer: no CUANTOR prima «Open in IBM Composer». É guardado um ficheiro .qasm. No Composer da IBM escolha File → Upload .qasm file.
- Uma máquina real: coloque a sua chave IBM, a instância (CRN) e o nome da máquina em IBM_QUANTUM_API_KEY, IBM_QUANTUM_CRN e IBM_QUANTUM_BACKEND (ou em ~/.config/cuantor/ibm.json) e depois execute `cuantor ibm run circuit.qasm --backend NAME`. A chave nunca sai do seu computador, exceto para ir para a IBM.

> Aviso honesto: esta parte ainda não foi testada numa máquina IBM real, apenas num servidor de faz de conta e com o simulador integrado. Podem ser necessárias pequenas correções. Os circuitos com reset ou if não podem ser enviados.

> **ELI5 — num fôlego:** Pode enviar o seu circuito para o site da IBM ou para uma máquina IBM real. Ainda não testámos a máquina real.

## Qualidade e auditoria

Antes da versão 0.2.1 fizemos os possíveis para estragar o programa: 59 testes automáticos, entradas aleatórias sem sentido, circuitos feitos para devorar toda a memória, ângulos impossíveis, as três calculadoras verificadas entre si e respostas falsas da IBM que mentem. Encontrámos e corrigimos 7 erros (veja o registo de alterações).

> **ELI5 — num fôlego:** Fizemos os possíveis para o estragar, encontrámos 7 erros e corrigimo-los.

[Registo de alterações](CHANGELOG.md)

## Transferência

Os programas para Windows, macOS (chip Apple e Intel) e Linux estão anexados a cada versão. Escolha o seu abaixo.

**[Última versão](https://github.com/chiuta/CUANTOR/releases/latest)**

- Windows · .zip
- macOS · Apple · .tar.gz
- macOS · Intel · .tar.gz
- Linux · .tar.gz

### Guia do utilizador (PDF)

Explicado como se tivesse 10 anos, com um pequeno resumo para uma criança de 5 anos depois de cada capítulo. O mesmo guia em 8 línguas.

**[Descarregar o guia (PDF)](docs/guide/CUANTOR-guide.en.pdf)** · Todas as línguas: [Română](docs/guide/CUANTOR-guide.ro.pdf) · [English](docs/guide/CUANTOR-guide.en.pdf) · [Français](docs/guide/CUANTOR-guide.fr.pdf) · [Deutsch](docs/guide/CUANTOR-guide.de.pdf) · [Español](docs/guide/CUANTOR-guide.es.pdf) · [Italiano](docs/guide/CUANTOR-guide.it.pdf) · [Português](docs/guide/CUANTOR-guide.pt.pdf) · [Magyar](docs/guide/CUANTOR-guide.hu.pdf)

> **ELI5 — num fôlego:** Escolha o seu computador, descarregue, pronto. O guia é um PDF.

## Licença

Ainda não foi definida nenhuma licença (escolha do autor).

---
Construído com Claude. Apenas simulação: não se reivindica nenhuma vantagem quântica.
