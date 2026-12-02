// Caminho relativo: app/core/tests/cost_units.rs
//! MT-58 and GER-12: costs in absolute units. Without units, costs are hundredths of A_FA
//! and T_FA, as before; with units, hundredths of logic gates or logic elements (LE) and of
//! nanoseconds, as a synthesis report gives them. The metrics are sums either way.

use dotree_core::expr::analyze;
use dotree_core::matrix::DotMatrix;
use dotree_core::reduce::{CellKind, CostUnits, Costs, Reduction};

#[test]
fn without_units_the_costs_are_relative_to_the_fa() {
    assert_eq!(Costs::default().units, None);
    let plain = serde_json::to_string(&Costs::default()).unwrap();
    assert!(!plain.contains("units"), "{plain}");
}

#[test]
fn the_units_go_in_the_json_by_name() {
    let names: Vec<String> = CostUnits::ALL
        .iter()
        .map(|u| serde_json::to_string(u).unwrap())
        .collect();
    assert_eq!(names, ["\"gatesNs\"", "\"leNs\""]);
    let c = Costs {
        units: Some(CostUnits::LeNs),
        ..Costs::default()
    };
    let json = serde_json::to_string(&c).unwrap();
    assert!(json.contains("\"units\":\"leNs\""), "{json}");
    assert_eq!(serde_json::from_str::<Costs>(&json).unwrap(), c);
    assert!(serde_json::from_str::<CostUnits>("\"um2Ps\"").is_err());
}

#[test]
fn absolute_units_allow_larger_values() {
    // A 31:5 of 26 FA of 5 gates is 130 gates: above the 100 of the relative costs.
    let gates = Costs {
        fa_area: 500,
        c315_area: Some(13_000),
        units: Some(CostUnits::GatesNs),
        ..Costs::default()
    };
    assert!(gates.is_valid());
    assert!(
        !Costs {
            units: None,
            ..gates
        }
        .is_valid(),
        "130 A_FA is above the relative limit"
    );
    assert!(
        !Costs {
            fa_area: Costs::MAX_ABSOLUTE + 1,
            ..gates
        }
        .is_valid()
    );
    assert!(
        Costs {
            fa_area: Costs::MAX_ABSOLUTE,
            ..gates
        }
        .is_valid()
    );
    assert!(
        !Costs {
            fa_delay: 0,
            ..gates
        }
        .is_valid()
    );
}

#[test]
fn the_metrics_are_sums_in_the_units_given() {
    // A+B+C as one FA, in LE and ns: 2 LE and 0.86 ns.
    let widths = "ABC".chars().map(|v| (v, 1)).collect();
    let m = DotMatrix::build(&analyze("A+B+C", &widths).unwrap()).unwrap();
    let mut r = Reduction::new(&m);
    r.set_costs(Costs {
        fa_area: 200,
        fa_delay: 86,
        units: Some(CostUnits::LeNs),
        ..Costs::default()
    });
    let ids: Vec<_> = r.points().iter().map(|p| p.id).collect();
    assert_eq!(r.form_cell(&ids), Ok(CellKind::Fa));
    assert_eq!(r.metrics().area, 200);
}

#[test]
fn the_vhdl_states_the_metrics_and_costs_in_their_units() {
    use dotree_core::netlist::Netlist;
    use dotree_core::vhdl::{DEFAULT_NAME, Language, generate};
    let widths = "ABC".chars().map(|v| (v, 1)).collect();
    let m = DotMatrix::build(&analyze("A+B+C", &widths).unwrap()).unwrap();
    for (units, lang, area, delay, sep) in [
        (CostUnits::GatesNs, Language::PtBr, "portas", "ns", ","),
        (CostUnits::GatesNs, Language::En, "gates", "ns", "."),
        (CostUnits::LeNs, Language::PtBr, "LE", "ns", ","),
    ] {
        let mut r = Reduction::new(&m);
        r.set_costs(Costs {
            fa_area: 500,
            fa_delay: 86,
            units: Some(units),
            ..Costs::default()
        });
        let ids: Vec<_> = r.points().iter().map(|p| p.id).collect();
        r.form_cell(&ids).unwrap();
        r.conclude_level().unwrap();
        let n = Netlist::from_reduction(&m, &r).unwrap();
        let fs = generate(&m, &n, DEFAULT_NAME, lang).unwrap();
        let top = &fs
            .iter()
            .find(|f| f.name == "dotree_circuito.vhd")
            .unwrap()
            .contents;
        assert!(top.contains(&format!(" 5 {area}; ")), "{top}");
        assert!(top.contains(&format!(" 0{sep}86 {delay}\n")), "{top}");
        assert!(
            top.contains(&format!(
                "FA 5 {area}, 0{sep}86 {delay}; HA 0{sep}5 {area}, 0{sep}5 {delay}"
            )),
            "{top}"
        );
        assert!(!top.contains("A_FA"), "{top}");
        assert!(top.is_ascii());
    }
}
