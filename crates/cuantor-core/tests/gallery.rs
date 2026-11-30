//! Galeria de circuite-exemplu: rezultate așteptate (calculate analitic) și export/import
//! OpenQASM 2.0 și 3.0 fără pierderi (aceleași probabilități după dus-întors).

use cuantor_core::examples::EXAMPLES;
use cuantor_core::*;

fn find(title: &str) -> &'static cuantor_core::examples::Example {
    EXAMPLES.iter().find(|e| e.title.contains(title)).unwrap_or_else(|| panic!("lipsește {title}"))
}

fn probs_of(p: &Program) -> Vec<f64> {
    // fără măsurători: starea finală; cu măsurători le ignorăm (comparăm porțile)
    let mut q = Program::new(p.n_qubits);
    for g in p.gates() {
        q.push(g.clone());
    }
    final_state(&q).unwrap().probabilities()
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn gallery_expected_results() {
    // Bell: 50% |00>, 50% |11>
    let p = probs_of(&qasm::parse(find("starea Bell").qasm).unwrap());
    assert!(near(p[0], 0.5) && near(p[3], 0.5));
    // GHZ 3: 50% |000>, 50% |111>
    let p = probs_of(&qasm::parse(find("GHZ").qasm).unwrap());
    assert!(near(p[0], 0.5) && near(p[7], 0.5));
    // Grover 2 qubiți: |11> cu probabilitate 1
    let p = probs_of(&qasm::parse(find("Grover").qasm).unwrap());
    assert!(near(p[3], 1.0));
    // QFT pe |5>: probabilități uniforme 1/8
    let p = probs_of(&qasm::parse(find("Fourier").qasm).unwrap());
    assert!(p.iter().all(|&x| near(x, 0.125)));
    // Deutsch–Jozsa echilibrat: registrul de intrare măsoară 11 (nenul) cu certitudine
    let prog = qasm::parse(find("Deutsch").qasm).unwrap();
    let c = sample(&prog, 50, &NoiseModel::default(), Some(7)).unwrap();
    for (k, n) in c.map.iter() {
        assert!(*n > 0 && k.get(0) && k.get(1), "DJ trebuie să dea 11");
    }
}

#[test]
fn gallery_roundtrips_qasm2_and_qasm3() {
    for e in EXAMPLES {
        let p = qasm::parse(e.qasm).unwrap_or_else(|er| panic!("{}: {er}", e.title));
        let want = probs_of(&p);
        for (name, text) in [("2.0", p.to_qasm()), ("3.0", p.to_qasm3())] {
            let q = qasm::parse(&text).unwrap_or_else(|er| panic!("{} ({name}): {er}\n{text}", e.title));
            assert_eq!(q.n_qubits, p.n_qubits, "{} ({name})", e.title);
            assert_eq!(q.instrs.len(), p.instrs.len(), "{} ({name})", e.title);
            if p.is_unitary() || !p.has_measure() {
                let got = probs_of(&q);
                assert!(want.iter().zip(&got).all(|(a, b)| near(*a, *b)), "{} ({name}) probabilități diferite", e.title);
            }
        }
    }
}

#[test]
fn qasm3_dynamic_roundtrip() {
    let p = qasm::parse(find("Teleportare").qasm).unwrap();
    let q = qasm::parse(&p.to_qasm3()).unwrap();
    assert_eq!(p.instrs.len(), q.instrs.len());
}
