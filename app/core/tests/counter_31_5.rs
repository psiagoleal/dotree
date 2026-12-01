// Caminho relativo: app/core/tests/counter_31_5.rs
//! MT-52, CMP-20, VHD-11 and GER-12: the one-column counter 31:5 (ADR 0005). Formed like
//! the others, from 31 points of one column; bit i of the count goes to column j + i. Its
//! default cost comes from the internal network of the VHDL: two 15:4 (22 FA, 5 deep) and a
//! 4-bit ripple adder of their counts with the 31st input as the incoming carry (4 FA, 4
//! deep), so 26 FA and 9 FA delays.

use std::collections::BTreeMap;

use dotree_core::expr::analyze;
use dotree_core::heights::{HeightHeaders, height_table, height_table_markdown};
use dotree_core::help::HelpLog;
use dotree_core::matrix::DotMatrix;
use dotree_core::netlist::Netlist;
use dotree_core::reduce::{CellKind, Costs, PointId, Reduction, Rejection, Time};
use dotree_core::state::Exercise;
use dotree_core::verify::Verifier;
use dotree_core::vhdl::{DEFAULT_NAME, Language, VhdlFile, generate};

/// Eight one-bit variables and 23 of their pairwise products: 31 points in column 0, so
/// a 31:5 is checked on all 256 vectors. At most 31, so W = 5 keeps every output.
const SRC: &str = "A+B+C+D+E+F+G+H + AB+AC+AD+AE+AF+AG+AH + BC+BD+BE+BF+BG+BH \
                   + CD+CE+CF+CG+CH + DE+DF+DG+DH + EF";

fn widths() -> BTreeMap<char, u32> {
    "ABCDEFGH".chars().map(|v| (v, 1)).collect()
}

fn matrix() -> DotMatrix {
    DotMatrix::build(&analyze(SRC, &widths()).unwrap()).unwrap()
}

fn column(r: &Reduction, c: u32) -> Vec<PointId> {
    r.points()
        .iter()
        .filter(|p| p.column == c)
        .map(|p| p.id)
        .collect()
}

/// The 31:5 over column 0, concluded.
fn one_counter() -> (DotMatrix, Reduction) {
    let m = matrix();
    let mut r = Reduction::new(&m);
    assert_eq!(r.form_cell(&column(&r, 0)), Ok(CellKind::C315));
    r.conclude_level().unwrap();
    (m, r)
}

#[test]
fn thirty_one_points_form_a_31_5_counter_checked_on_every_input() {
    let m = matrix();
    assert_eq!(m.output_width, 5);
    let r = Reduction::new(&m);
    assert_eq!(r.heights(), [31, 0, 0, 0, 0]);
    let (m, r) = one_counter();
    let signals: Vec<String> = r.points().iter().map(|p| r.signal(p)).collect();
    assert_eq!(signals, ["s1", "k1", "k1_2", "k1_3", "k1_4"]);
    assert!(r.points().iter().all(|p| p.ready == Time(900)));
    assert!(r.is_complete());
    let mt = r.metrics();
    assert_eq!((mt.c73, mt.c154, mt.c315), (0, 0, 1));
    assert_eq!((mt.area, mt.delay), (2600, Time(900)));
    let n = Netlist::from_reduction(&m, &r).unwrap();
    assert_eq!((n.area(), n.delay()), (2600, Time(900)));
    let mut v = Verifier::new(n);
    let p = v.run_to_end();
    assert!(p.counterexample.is_none(), "{:?}", p.counterexample);
    assert_eq!(p.checked, 256);
}

#[test]
fn counts_between_15_and_31_are_refused() {
    let m = matrix();
    let mut r = Reduction::new(&m);
    let ids = column(&r, 0);
    for n in (16..31).chain([8, 14]) {
        assert_eq!(
            r.form_cell(&ids[..n]),
            Err(Rejection::WrongCount { count: n })
        );
    }
    assert_eq!(CellKind::with_inputs(31), Some(CellKind::C315));
    assert_eq!((CellKind::C315.inputs(), CellKind::C315.outputs()), (31, 5));
    assert_eq!(CellKind::C315.instance(3), "C315_3");
}

#[test]
fn the_default_cost_is_its_fa_network_and_it_can_have_its_own() {
    let c = Costs::default();
    assert_eq!(c.area(CellKind::C315), 2600);
    assert_eq!(c.delay(CellKind::C315), Time(900));
    let c = Costs {
        fa_area: 120,
        fa_delay: 40,
        ..Costs::default()
    };
    assert_eq!(c.area(CellKind::C315), 3120);
    assert_eq!(c.delay(CellKind::C315), Time(360));
    let own = Costs {
        c315_area: Some(1500),
        c315_delay: Some(450),
        ..Costs::default()
    };
    assert!(own.is_valid());
    assert_eq!(own.area(CellKind::C315), 1500);
    assert_eq!(own.delay(CellKind::C315), Time(450));
    assert_eq!(own.area(CellKind::C154), 1100, "the others keep theirs");
    for bad in [Some(0), Some(Costs::MAX + 1)] {
        assert!(
            !Costs {
                c315_delay: bad,
                ..Costs::default()
            }
            .is_valid()
        );
    }
}

#[test]
fn a_31_5_goes_to_the_file_and_comes_back() {
    let (_, mut r) = one_counter();
    r.set_costs(Costs {
        c315_area: Some(2000),
        ..Costs::default()
    });
    let ex = Exercise::capture(SRC, &widths(), &r, None, HelpLog::default());
    let json = ex.to_json();
    assert!(json.contains("\"kind\": \"c315\""), "{json}");
    assert!(json.contains("\"c315Area\": 2000"), "{json}");
    assert!(!json.contains("c315Delay"), "unset costs stay out: {json}");
    let back = Exercise::parse(&json).unwrap();
    assert_eq!(back, ex);
    let (_, again) = back.restore().unwrap();
    assert_eq!(again.levels(), r.levels());
    assert_eq!(again.costs(), r.costs());
    let wrong = json.replacen("\"c315\"", "\"c154\"", 1);
    assert!(Exercise::parse(&wrong).unwrap().restore().is_err());
}

#[test]
fn cmp18_the_31_5_column_appears_only_when_one_is_used() {
    let headers = HeightHeaders {
        level: "Nível",
        current: "atual",
        result: "Resultado",
    };
    let (_, r) = one_counter();
    let rows = height_table(&r);
    assert_eq!(rows[0].c315, 1);
    let md = height_table_markdown(&rows, headers);
    assert!(
        md.starts_with(
            "| Nível | $2^4$ | $2^3$ | $2^2$ | $2^1$ | $2^0$ | FA | HA | 7:3 | 15:4 | 31:5 |\n"
        ),
        "{md}"
    );
    assert!(
        md.contains("| 0 | 0 | 0 | 0 | 0 | 31 | 0 | 0 | 0 | 0 | 1 |\n"),
        "{md}"
    );

    // A 7:3 alone keeps the two columns it had.
    let m = matrix();
    let mut r = Reduction::new(&m);
    r.form_cell(&column(&r, 0)[..7]).unwrap();
    let md = height_table_markdown(&height_table(&r), headers);
    assert!(md.contains("| FA | HA | 7:3 | 15:4 |\n"), "{md}");
}

// ---------------------------------------------------------------- VHDL (VHD-11)

fn text<'a>(fs: &'a [VhdlFile], name: &str) -> &'a str {
    &fs.iter()
        .find(|f| f.name == name)
        .unwrap_or_else(|| panic!("no {name}"))
        .contents
}

#[test]
fn vhd11_a_31_5_brings_the_15_4_and_the_7_3_it_is_made_of() {
    let (m, r) = one_counter();
    let fs = generate(
        &m,
        &Netlist::from_reduction(&m, &r).unwrap(),
        DEFAULT_NAME,
        Language::PtBr,
    )
    .unwrap();
    let names: Vec<&str> = fs
        .iter()
        .map(|f| f.name.as_str())
        .filter(|n| n.ends_with(".vhd"))
        .collect();
    assert_eq!(
        names[..4],
        [
            "full_adder.vhd",
            "counter_7_3.vhd",
            "counter_15_4.vhd",
            "counter_31_5.vhd"
        ]
    );
    let c = text(&fs, "counter_31_5.vhd");
    assert!(c.contains("entity counter_31_5 is"));
    assert_eq!(c.matches(": counter_15_4 port map").count(), 2);
    assert_eq!(c.matches(": full_adder port map").count(), 4);
    // Inputs 0 to 14 to the first 15:4, 15 to 29 to the second.
    let cb: Vec<String> = (0..15).map(|i| format!("x{i} => x{}", 15 + i)).collect();
    assert!(c.contains(&format!(
        "    CB : counter_15_4 port map ({}, y0 => b0, y1 => b1, y2 => b2, y3 => b3);\n",
        cb.join(", ")
    )));
    assert!(c.contains("    CA : counter_15_4 port map (x0 => x0, "));
    // The 31st input is the incoming carry of the ripple adder.
    assert!(
        c.contains("FA1 : full_adder port map (x => a0, y => b0, z => x30, s => y0, k => c1);")
    );
    assert!(c.contains("FA4 : full_adder port map (x => a3, y => b3, z => c3, s => y3, k => y4);"));
    assert!(c.contains("\nend counter_31_5;\n"));
    let top = text(&fs, "dotree_circuito.vhd");
    assert!(top.contains("component counter_31_5 is"));
    assert!(!top.contains("component counter_15_4 is"));
    assert!(top.contains("y3 => k1_3, y4 => k1_4);  -- 2^0\n"));
    assert!(top.contains("-- Metricas: 0 FA, 0 HA, 1 31:5, 23 AND; area 26 A_FA; atraso 9 T_FA\n"));
    for f in &fs {
        assert!(f.contents.is_ascii(), "{}", f.name);
    }
    // The name of the entity is reserved, like the others.
    let n = Netlist::from_reduction(&m, &r).unwrap();
    assert!(generate(&m, &n, "counter_31_5", Language::PtBr).is_err());
    assert!(generate(&m, &n, "C315_1", Language::PtBr).is_err());
}
