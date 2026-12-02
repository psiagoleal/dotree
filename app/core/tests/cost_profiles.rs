// Caminho relativo: app/core/tests/cost_profiles.rs
//! MT-56, GER-12, VHD-12 and ADR 0006: the measured cost sets. A set says where its values
//! came from (docs/estudos/contadores-por-tecnologia), holds only while the values are the
//! measured ones, travels in the file, and picks the architecture of the 7:3 in the VHDL,
//! so the VHDL is the circuit that was measured.

use std::collections::BTreeMap;

use dotree_core::expr::analyze;
use dotree_core::help::HelpLog;
use dotree_core::matrix::DotMatrix;
use dotree_core::netlist::Netlist;
use dotree_core::reduce::{CellKind, CostProfile, CostUnits, Costs, Reduction};
use dotree_core::state::Exercise;
use dotree_core::verify::Verifier;
use dotree_core::vhdl::{DEFAULT_NAME, Language, VhdlFile, generate};

fn set(ha: (u32, u32), c73: (u32, u32), c154: (u32, u32), c315: (u32, u32)) -> [u32; 8] {
    [ha.0, ha.1, c73.0, c73.1, c154.0, c154.1, c315.0, c315.1]
}

fn values(c: &Costs) -> [u32; 8] {
    let own = |v: Option<u32>| v.expect("a measured set gives every counter its own cost");
    [
        c.ha_area,
        c.ha_delay,
        own(c.c73_area),
        own(c.c73_delay),
        own(c.c154_area),
        own(c.c154_delay),
        own(c.c315_area),
        own(c.c315_delay),
    ]
}

#[test]
fn the_sets_are_the_tables_of_the_study() {
    // The last lines of `python3 -I tabela.py resultados.txt`, in hundredths.
    let asic = CostProfile::AsicSky130.costs();
    assert_eq!((asic.fa_area, asic.fa_delay), (100, 100));
    assert_eq!(
        values(&asic),
        set((87, 52), (620, 169), (2080, 306), (4686, 478))
    );
    assert_eq!(
        values(&CostProfile::FpgaLut6.costs()),
        set((100, 100), (250, 200), (750, 400), (1850, 600))
    );
    assert_eq!(
        values(&CostProfile::FpgaLut4.costs()),
        set((100, 100), (400, 300), (1150, 500), (2700, 700))
    );
    // MT-57: the DE2 in Quartus, in hundredths of LE and ns, with the FA of its own.
    let de2 = CostProfile::QuartusDe2.costs();
    assert_eq!((de2.fa_area, de2.fa_delay), (200, 86));
    assert_eq!(
        values(&de2),
        set((200, 86), (800, 278), (2200, 454), (5500, 570))
    );
    assert_eq!(de2.units, Some(CostUnits::LeNs));
    for p in [
        CostProfile::AsicSky130,
        CostProfile::FpgaLut6,
        CostProfile::FpgaLut4,
    ] {
        let c = p.costs();
        assert_eq!((c.fa_area, c.fa_delay, c.units), (100, 100, None), "{p:?}");
    }
    for p in CostProfile::ALL {
        let c = p.costs();
        assert_eq!(c.profile, Some(p));
        assert!(c.is_valid(), "{p:?}");
    }
    assert_eq!(Costs::default().profile, None);
}

#[test]
fn a_set_holds_only_while_its_values_are_the_measured_ones() {
    let c = CostProfile::FpgaLut6.costs();
    let edited = Costs {
        c73_area: Some(300),
        ..c
    };
    assert!(
        !edited.is_valid(),
        "a set with an edited value is not that set"
    );
    assert!(
        Costs {
            profile: None,
            ..edited
        }
        .is_valid(),
        "the same values as one's own costs are fine"
    );
    assert!(
        !Costs {
            profile: Some(CostProfile::AsicSky130),
            ..c
        }
        .is_valid(),
        "the values of one set under the name of another"
    );
}

#[test]
fn the_set_goes_in_the_json_by_name_and_only_when_there_is_one() {
    let json = serde_json::to_string(&CostProfile::AsicSky130.costs()).unwrap();
    assert!(json.contains("\"profile\":\"asicSky130\""), "{json}");
    let back: Costs = serde_json::from_str(&json).unwrap();
    assert_eq!(back, CostProfile::AsicSky130.costs());
    let plain = serde_json::to_string(&Costs::default()).unwrap();
    assert!(!plain.contains("profile"), "{plain}");
    let names: Vec<String> = CostProfile::ALL
        .iter()
        .map(|p| serde_json::to_string(p).unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "\"asicSky130\"",
            "\"fpgaLut6\"",
            "\"fpgaLut4\"",
            "\"quartusDe2\""
        ]
    );
    assert!(serde_json::from_str::<CostProfile>("\"asicTsmc\"").is_err());
}

// ---------------------------------------------------------------- a 7:3 over A..G

const SRC: &str = "A+B+C+D+E+F+G";

fn widths() -> BTreeMap<char, u32> {
    "ABCDEFG".chars().map(|v| (v, 1)).collect()
}

fn seven(costs: Costs) -> (DotMatrix, Reduction) {
    let m = DotMatrix::build(&analyze(SRC, &widths()).unwrap()).unwrap();
    let mut r = Reduction::new(&m);
    r.set_costs(costs);
    let ids: Vec<_> = r.points().iter().map(|p| p.id).collect();
    assert_eq!(r.form_cell(&ids), Ok(CellKind::C73));
    r.conclude_level().unwrap();
    (m, r)
}

#[test]
fn the_exercise_file_keeps_the_set() {
    let (_, r) = seven(CostProfile::FpgaLut4.costs());
    let ex = Exercise::capture(SRC, &widths(), &r, None, HelpLog::default());
    let json = ex.to_json();
    assert!(json.contains("\"profile\": \"fpgaLut4\""), "{json}");
    let (_, again) = Exercise::parse(&json).unwrap().restore().unwrap();
    assert_eq!(again.costs(), CostProfile::FpgaLut4.costs());
    // A file whose values were edited by hand under the name of a set is refused.
    let edited = json.replacen("\"c73Area\": 400", "\"c73Area\": 401", 1);
    assert_ne!(edited, json);
    assert!(Exercise::parse(&edited).and_then(|e| e.restore()).is_err());
}

fn files(costs: Costs, lang: Language) -> Vec<VhdlFile> {
    let (m, r) = seven(costs);
    let n = Netlist::from_reduction(&m, &r).unwrap();
    let mut v = Verifier::new(n.clone());
    assert!(v.run_to_end().counterexample.is_none());
    generate(&m, &n, DEFAULT_NAME, lang).unwrap()
}

fn text<'a>(fs: &'a [VhdlFile], name: &str) -> &'a str {
    &fs.iter()
        .find(|f| f.name == name)
        .unwrap_or_else(|| panic!("no {name}"))
        .contents
}

const STUDY: &str = "https://github.com/psiagoleal/dotree/blob/main/docs/estudos/contadores-por-tecnologia/README.md";

#[test]
fn vhd12_without_a_set_the_7_3_is_its_fa_network() {
    for costs in [
        Costs::default(),
        Costs {
            c73_area: Some(250),
            ..Costs::default()
        },
    ] {
        let fs = files(costs, Language::PtBr);
        let c = text(&fs, "counter_7_3.vhd");
        assert!(c.contains("architecture structural of counter_7_3 is"));
        assert_eq!(c.matches(": full_adder port map").count(), 4);
        assert!(!c.contains(STUDY));
    }
}

#[test]
fn vhd12_the_asic_set_gives_the_thermometer_7_3_without_fa() {
    let fs = files(CostProfile::AsicSky130.costs(), Language::PtBr);
    let c = text(&fs, "counter_7_3.vhd");
    assert!(
        c.contains("architecture termometro of counter_7_3 is"),
        "{c}"
    );
    assert!(!c.contains("component full_adder"), "no FA inside: {c}");
    assert!(c.contains("    y1 <= (t2 and not t4) or t6;\n"));
    assert!(c.contains("    y2 <= t4;\n"));
    assert!(c.contains(STUDY));
    assert!(c.contains("ASIC sky130"));
    let top = text(&fs, "dotree_circuito.vhd");
    assert!(
        top.contains(&format!(
            "-- Custos: ASIC sky130, rapido, medidos por sintese ({STUDY})\n"
        )),
        "{top}"
    );
    assert!(top.contains("; 7:3 6,2 A_FA, 1,69 T_FA\n"), "{top}");
    for f in &fs {
        assert!(f.contents.is_ascii(), "{}", f.name);
    }
}

#[test]
fn vhd12_the_fpga_sets_give_the_7_3_described_by_its_function() {
    for (p, name) in [
        (CostProfile::FpgaLut6, "FPGA LUT6"),
        (CostProfile::FpgaLut4, "FPGA LUT4"),
        (CostProfile::QuartusDe2, "Quartus DE2"),
    ] {
        let fs = files(p.costs(), Language::En);
        let c = text(&fs, "counter_7_3.vhd");
        assert!(
            c.contains("architecture funcional of counter_7_3 is"),
            "{c}"
        );
        assert!(c.contains("use ieee.numeric_std.all;\n"));
        assert!(!c.contains("component full_adder"), "{c}");
        assert!(c.contains(name), "{c}");
        let top = text(&fs, "dotree_circuito.vhd");
        assert!(
            top.contains(&format!(
                "-- Costs: {name}, measured by synthesis ({STUDY})\n"
            )),
            "{top}"
        );
    }
}

#[test]
fn mt57_the_de2_set_is_the_set_only_in_its_units() {
    let de2 = CostProfile::QuartusDe2.costs();
    assert!(de2.is_valid());
    assert!(
        !Costs { units: None, ..de2 }.is_valid(),
        "the DE2 numbers in A_FA are not the DE2 set"
    );
    assert!(
        !Costs {
            units: Some(CostUnits::GatesNs),
            ..de2
        }
        .is_valid()
    );
}
