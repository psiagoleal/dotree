// Caminho relativo: app/core/examples/vhdl_referencia.rs
//! Writes the VHDL of the reference cases for the GHDL job in CI (spec 06, VHD-01, VHD-04).
//!
//!   cargo run -p dotree-core --example vhdl_referencia -- <dir>
//!
//! Each case goes to its own subdirectory, and `<dir>/casos.txt` lists, one per line:
//! `<subdir> <testbench entity> <expect> <reports>`, where `<expect>` is `ok` (the
//! testbench must report all cases correct) or `falha` (it must fail: a deliberately
//! broken circuit), and `<reports>` is how many "all correct" lines an `ok` run prints (2
//! for the circuit testbench, structural and behavioral; 1 for the board testbench).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use dotree_core::expr::analyze;
use dotree_core::help::dadda_solution;
use dotree_core::matrix::DotMatrix;
use dotree_core::netlist::{Netlist, Wire};
use dotree_core::reduce::{CostProfile, Reduction};
use dotree_core::vhdl::{
    BEHAVIORAL_SUFFIX, BOARD_SUFFIX, DEFAULT_NAME, Language, VhdlFile, generate,
};

fn matrix(src: &str, widths: &[(char, u32)]) -> DotMatrix {
    let w: BTreeMap<char, u32> = widths.iter().copied().collect();
    DotMatrix::build(&analyze(src, &w).expect("valid expression")).expect("valid matrix")
}

/// Forms the cells of one level by `(column, signals)`, then concludes it.
fn level(r: &mut Reduction, cells: &[(u32, &[&str])]) {
    for &(column, signals) in cells {
        let ids: Vec<usize> = signals
            .iter()
            .map(|s| {
                r.points()
                    .iter()
                    .find(|p| p.column == column && r.signal(p) == *s)
                    .expect("point")
                    .id
            })
            .collect();
        r.form_cell(&ids).expect("valid cell");
    }
    r.conclude_level().expect("level with cells");
}

/// R2 (spec 00): the reference solution of R1.
fn r2() -> (DotMatrix, Netlist) {
    let m = matrix(
        "A*B + C*D + 3(E+F) + G",
        &[
            ('A', 3),
            ('B', 3),
            ('C', 2),
            ('D', 2),
            ('E', 2),
            ('F', 1),
            ('G', 1),
        ],
    );
    let mut r = Reduction::new(&m);
    level(
        &mut r,
        &[
            (1, &["a0_b1", "a1_b0", "c0_d1"]),
            (1, &["c1_d0", "e1", "e0"]),
            (2, &["a0_b2", "a1_b1"]),
        ],
    );
    level(
        &mut r,
        &[
            (1, &["f0", "s1", "s2"]),
            (2, &["a2_b0", "c1_d1", "e1"]),
            (2, &["s3", "k1", "k2"]),
            (3, &["a1_b2", "a2_b1", "k3"]),
        ],
    );
    level(
        &mut r,
        &[
            (0, &["a0_b0", "c0_d0", "e0"]),
            (2, &["s5", "k4", "s6"]),
            (3, &["k5", "s7", "k6"]),
            (4, &["a2_b2", "k7"]),
        ],
    );
    r.close_with_cpa().expect("CPA");
    let n = Netlist::from_reduction(&m, &r).expect("complete");
    (m, n)
}

/// Dadda's solution (spec 03, AJU-05) as a netlist.
fn dadda(m: &DotMatrix) -> Netlist {
    Netlist::from_reduction(m, &dadda_solution(m)).expect("Dadda's solution is complete")
}

fn write(
    dir: &Path,
    case: &str,
    m: &DotMatrix,
    n: &Netlist,
    lang: Language,
    expect: &str,
    list: &mut String,
) {
    let files = generate(m, n, DEFAULT_NAME, lang).expect("generate");
    let tb = format!("tb_{DEFAULT_NAME}");
    write_files(dir, case, &files, (&tb, expect, 2), list);
}

/// Writes `files` to `<dir>/<case>` and lists the case with `(testbench, expect, reports)`.
fn write_files(
    dir: &Path,
    case: &str,
    files: &[VhdlFile],
    (tb, expect, reports): (&str, &str, u32),
    list: &mut String,
) {
    let sub = dir.join(case);
    fs::create_dir_all(&sub).expect("create dir");
    // Only VHDL is analyzed; the Quartus files go along for the record.
    let order: Vec<&str> = files
        .iter()
        .map(|f| f.name.as_str())
        .filter(|f| f.ends_with(".vhd"))
        .collect();
    for f in files {
        fs::write(sub.join(&f.name), &f.contents).expect("write file");
    }
    // Analysis order: components, top, testbench (the order `generate` returns).
    fs::write(sub.join("ordem.txt"), order.join(" ") + "\n").expect("write order");
    list.push_str(&format!("{case} {tb} {expect} {reports}\n"));
}

fn main() {
    let dir = std::env::args()
        .nth(1)
        .expect("usage: vhdl_referencia <dir>");
    let dir = Path::new(&dir);
    let mut list = String::new();

    let (m, n) = r2();
    write(dir, "r2", &m, &n, Language::PtBr, "ok", &mut list);

    // VER-03 / VHD-04: FA16 gets k14 (weight 2^3) where k15 (weight 2^4) belongs.
    let mut broken = n.clone();
    broken.cells[15].inputs[2] = Wire::Carry(14);
    write(
        dir,
        "r2_quebrado",
        &m,
        &broken,
        Language::PtBr,
        "falha",
        &mut list,
    );

    // VHD-10: the behavioral twin of R2 with its first `+` turned into `-`; the testbench
    // must catch it while the structural top stays correct.
    let mut files = generate(&m, &n, DEFAULT_NAME, Language::PtBr).expect("generate");
    let beh = format!("{DEFAULT_NAME}{BEHAVIORAL_SUFFIX}.vhd");
    let f = files
        .iter_mut()
        .find(|f| f.name == beh)
        .expect("behavioral file");
    assert!(f.contents.contains("\n            + "), "a sum to break");
    f.contents = f
        .contents
        .replacen("\n            + ", "\n            - ", 1);
    let tb = format!("tb_{DEFAULT_NAME}");
    write_files(
        dir,
        "r2_comp_quebrado",
        &files,
        (&tb, "falha", 2),
        &mut list,
    );

    let m3 = matrix("A", &[('A', 4)]);
    write(dir, "r3", &m3, &dadda(&m3), Language::En, "ok", &mut list);

    // R4 with Dadda's solution (spec 06, VHD-01).
    let m4 = matrix("A*B", &[('A', 4), ('B', 4)]);
    write(dir, "r4", &m4, &dadda(&m4), Language::PtBr, "ok", &mut list);

    // 21 input bits: the testbench uses the 4096-vector sample.
    let ms = matrix("A + 2048B", &[('A', 11), ('B', 10)]);
    write(
        dir,
        "amostra",
        &ms,
        &dadda(&ms),
        Language::En,
        "ok",
        &mut list,
    );

    // EXP-15: an additive constant, its fixed dots tied to '1' (and the board top with it).
    let mk = matrix("5A + 3B + 6", &[('A', 3), ('B', 3)]);
    write(
        dir,
        "constante",
        &mk,
        &dadda(&mk),
        Language::PtBr,
        "ok",
        &mut list,
    );

    // A coefficient beyond a VHDL-93 integer: the behavioral twin writes it as a bit string.
    let mc = matrix("3000000000A", &[('A', 2)]);
    write(
        dir,
        "coef_grande",
        &mc,
        &dadda(&mc),
        Language::En,
        "ok",
        &mut list,
    );

    // Spec 10 (PLA-06): the DE2 top of R2 under its own testbench.
    let files = generate(&m, &n, DEFAULT_NAME, Language::PtBr).expect("generate");
    let tb = format!("tb_{DEFAULT_NAME}{BOARD_SUFFIX}");
    write_files(dir, "r2_placa", &files, (&tb, "ok", 1), &mut list);

    // PLA-06: the board top with digit 1 drawn as a 7; the board testbench must catch it.
    let mut broken = files.clone();
    let top = format!("{DEFAULT_NAME}{BOARD_SUFFIX}.vhd");
    let f = broken
        .iter_mut()
        .find(|f| f.name == top)
        .expect("board top");
    let one = "when \"0001\" => return \"1111001\";";
    assert!(f.contents.contains(one), "digit 1 to break");
    f.contents = f
        .contents
        .replace(one, "when \"0001\" => return \"1111000\";");
    write_files(
        dir,
        "r2_placa_quebrada",
        &broken,
        (&tb, "falha", 1),
        &mut list,
    );

    // W = 21 on the board: LEDR gets the 18 low bits, HEX5 a single bit (PLA-03, PLA-04).
    let mw = matrix("1048576A + B", &[('A', 1), ('B', 9)]);
    let files = generate(&mw, &dadda(&mw), DEFAULT_NAME, Language::En).expect("generate");
    write_files(dir, "placa_larga", &files, (&tb, "ok", 1), &mut list);

    // Variables named like the testbench locals of before (`n`, `v`, `i`, `j`) and like the
    // behavioral constant (`W`): VHDL ignores case, so each name must stay distinct.
    let vars: Vec<(char, u32)> = ['I', 'J', 'N', 'V', 'W'].map(|v| (v, 2)).to_vec();
    let mn = matrix("I*J + N + V*W", &vars);
    write(
        dir,
        "nomes",
        &mn,
        &dadda(&mn),
        Language::PtBr,
        "ok",
        &mut list,
    );

    // MT-49: lone bits of S and K beside the outputs s1 and k1 of FA1 (`s1_in`, `k1_in`).
    let msk = matrix("S + K + 2S + A", &[('S', 2), ('K', 2), ('A', 2)]);
    write(
        dir,
        "nomes_s_k",
        &msk,
        &dadda(&msk),
        Language::En,
        "ok",
        &mut list,
    );

    // MT-25a: the 32 x 32 multiplier with Dadda's solution, at the limits of spec 01.
    let m32 = matrix("A*B", &[('A', 32), ('B', 32)]);
    write(
        dir,
        "mult32",
        &m32,
        &dadda(&m32),
        Language::PtBr,
        "ok",
        &mut list,
    );

    // VHD-11 (MT-32a): the counters on every input, alone and in a reduction of R1.
    for (case, n, lang) in [("c73", 7, Language::PtBr), ("c154", 15, Language::En)] {
        let vars: Vec<(char, u32)> = ('A'..='O').take(n).map(|v| (v, 1)).collect();
        let src: Vec<String> = vars.iter().map(|(v, _)| v.to_string()).collect();
        let mc = matrix(&src.join("+"), &vars);
        let mut r = Reduction::new(&mc);
        let ids: Vec<usize> = r.points().iter().map(|p| p.id).collect();
        r.form_cell(&ids).expect("a counter");
        r.conclude_level().expect("level with cells");
        let nc = Netlist::from_reduction(&mc, &r).expect("complete");
        write(dir, case, &mc, &nc, lang, "ok", &mut list);
    }
    // VHD-12 (MT-56): with a measured set, the 7:3 is the measured architecture, and the
    // 15:4 and the 31:5 are made of it: the thermometer for the ASIC, the function for the
    // FPGA and the DE2. Each set on the 7:3, the 15:4 and the 31:5.
    let src31 = "A+B+C+D+E+F+G+H + AB+AC+AD+AE+AF+AG+AH + BC+BD+BE+BF+BG+BH \
                 + CD+CE+CF+CG+CH + DE+DF+DG+DH + EF";
    for (tag, p) in [
        ("asic", CostProfile::AsicSky130),
        ("lut6", CostProfile::FpgaLut6),
        ("lut4", CostProfile::FpgaLut4),
        // MT-57: the DE2 in Quartus, in LE and ns (MT-58), with the function's 7:3.
        ("de2", CostProfile::QuartusDe2),
    ] {
        for (kind, n) in [("c73", 7), ("c154", 15), ("c315", 31)] {
            let (src, vars): (String, Vec<(char, u32)>) = if n == 31 {
                (src31.into(), ('A'..='H').map(|v| (v, 1)).collect())
            } else {
                let vars: Vec<(char, u32)> = ('A'..='O').take(n).map(|v| (v, 1)).collect();
                let src: Vec<String> = vars.iter().map(|(v, _)| v.to_string()).collect();
                (src.join("+"), vars)
            };
            let mc = matrix(&src, &vars);
            let mut r = Reduction::new(&mc);
            r.set_costs(p.costs());
            let ids: Vec<usize> = r.points().iter().map(|p| p.id).collect();
            r.form_cell(&ids).expect("a counter");
            r.conclude_level().expect("level with cells");
            let nc = Netlist::from_reduction(&mc, &r).expect("complete");
            write(
                dir,
                &format!("{kind}_{tag}"),
                &mc,
                &nc,
                Language::PtBr,
                "ok",
                &mut list,
            );
            // The thermometer with y1 = t2 or t6 (the 4s and 5s count as 2s and 3s).
            if (kind, tag) == ("c73", "asic") {
                let mut files = generate(&mc, &nc, DEFAULT_NAME, Language::PtBr).expect("vhdl");
                let f = files
                    .iter_mut()
                    .find(|f| f.name == "counter_7_3.vhd")
                    .expect("counter file");
                let y1 = "y1 <= (t2 and not t4) or t6;";
                assert!(f.contents.contains(y1), "a thermometer to break");
                f.contents = f.contents.replace(y1, "y1 <= t2 or t6;");
                let tb = format!("tb_{DEFAULT_NAME}");
                write_files(
                    dir,
                    "c73_asic_quebrado",
                    &files,
                    (&tb, "falha", 2),
                    &mut list,
                );
            }
        }
    }

    let (m1, n1) = r1_with_7_3();
    write(dir, "r1_c73", &m1, &n1, Language::PtBr, "ok", &mut list);

    // The 7:3 with its last FA's outputs swapped: the testbench must catch it.
    let mut files = generate(&m1, &n1, DEFAULT_NAME, Language::PtBr).expect("generate");
    let f = files
        .iter_mut()
        .find(|f| f.name == "counter_7_3.vhd")
        .expect("counter file");
    let last = "s => y1, k => y2);";
    assert!(f.contents.contains(last), "an FA to break");
    f.contents = f.contents.replace(last, "s => y2, k => y1);");
    let tb = format!("tb_{DEFAULT_NAME}");
    write_files(dir, "r1_c73_quebrado", &files, (&tb, "falha", 2), &mut list);

    // MT-52: the 31:5 over 31 points of column 0 (8 one-bit variables and 23 of their
    // products, so all 256 vectors), and the same with its last FA's outputs swapped.
    let src = "A+B+C+D+E+F+G+H + AB+AC+AD+AE+AF+AG+AH + BC+BD+BE+BF+BG+BH \
               + CD+CE+CF+CG+CH + DE+DF+DG+DH + EF";
    let vars: Vec<(char, u32)> = ('A'..='H').map(|v| (v, 1)).collect();
    let m31 = matrix(src, &vars);
    let mut r = Reduction::new(&m31);
    let ids: Vec<usize> = r.points().iter().map(|p| p.id).collect();
    assert_eq!(ids.len(), 31);
    r.form_cell(&ids).expect("a 31:5");
    r.conclude_level().expect("level with cells");
    let n31 = Netlist::from_reduction(&m31, &r).expect("complete");
    write(dir, "c315", &m31, &n31, Language::PtBr, "ok", &mut list);
    let mut files = generate(&m31, &n31, DEFAULT_NAME, Language::PtBr).expect("generate");
    let f = files
        .iter_mut()
        .find(|f| f.name == "counter_31_5.vhd")
        .expect("counter file");
    let last = "s => y3, k => y4);";
    assert!(f.contents.contains(last), "an FA to break");
    f.contents = f.contents.replace(last, "s => y4, k => y3);");
    write_files(dir, "c315_quebrado", &files, (&tb, "falha", 2), &mut list);

    fs::write(dir.join("casos.txt"), list).expect("write list");
}

/// R1 with a 7:3 over the seven points of column 1, then FA only, every 3 points of each
/// column per level, and the CPA.
fn r1_with_7_3() -> (DotMatrix, Netlist) {
    let m = matrix(
        "A*B + C*D + 3(E+F) + G",
        &[
            ('A', 3),
            ('B', 3),
            ('C', 2),
            ('D', 2),
            ('E', 2),
            ('F', 1),
            ('G', 1),
        ],
    );
    let mut r = Reduction::new(&m);
    let col = |r: &Reduction, c: u32| -> Vec<usize> {
        r.points()
            .iter()
            .filter(|p| p.column == c)
            .map(|p| p.id)
            .collect()
    };
    r.form_cell(&col(&r, 1)).expect("a 7:3");
    r.conclude_level().expect("level with cells");
    while r.cpa_status().is_err() {
        for c in 0..m.output_width {
            for g in col(&r, c).chunks_exact(3) {
                r.form_cell(g).expect("an FA");
            }
        }
        r.conclude_level().expect("level with cells");
    }
    r.close_with_cpa().expect("CPA");
    let n = Netlist::from_reduction(&m, &r).expect("complete");
    (m, n)
}
