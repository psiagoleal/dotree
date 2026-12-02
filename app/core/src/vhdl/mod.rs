// Caminho relativo: app/core/src/vhdl/mod.rs
//! Structural VHDL-93 template of the circuit (spec 06; MT-10).
//!
//! Generates `full_adder.vhd`, `half_adder.vhd` (only when there are HAs), the counters
//! `counter_7_3.vhd`, `counter_15_4.vhd` and `counter_31_5.vhd` (only when used, ADR 0005), the structural
//! top, a behavioral twin with the same ports (`<name>_comportamental`, MT-21) and an
//! exhaustive (or sampled) testbench that checks both. Identifiers are those of the diagram and
//! the wiring table (spec 05). Comments and testbench messages follow the interface language:
//! their templates live here, in both languages, as ADR 0001 allows for generated artifacts.
//! Every generated file is plain ASCII: VHDL-93 sources are Latin-1, and GHDL rejects
//! characters such as an em dash even inside comments, so Portuguese goes without accents.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use crate::board::{self, DE2_PINS, DISPLAYS, LEDS, MAX_INPUT_BITS, SEGMENTS};
use crate::expr::Polynomial;
use crate::matrix::DotMatrix;
use crate::netlist::{Netlist, Wire};
use crate::reduce::{CellKind, CostProfile, CostUnits, Costs, Time};
use crate::verify::sample_vectors;

/// `to_bin` of the testbenches: a vector as a string of 0s and 1s for the reports.
/// Its names, like every local of the testbenches, are longer than one letter: VHDL ignores
/// case, so a local `n` or `v` would hide the port of a variable `N` or `V`.
const TO_BIN: &str = "    function to_bin(bits : std_logic_vector) return string is\n\
             \x20       variable str : string(1 to bits'length);\n\
             \x20       variable pos : integer := 1;\n\
             \x20   begin\n\
             \x20       for idx in bits'range loop\n\
             \x20           if bits(idx) = '1' then str(pos) := '1'; else str(pos) := '0'; end if;\n\
             \x20           pos := pos + 1;\n\
             \x20       end loop;\n\
             \x20       return str;\n\
             \x20   end function to_bin;\n";

/// Language of comments and testbench messages (VHD-06).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    PtBr,
    En,
}

/// Up to this many input bits the testbench is exhaustive; above, it uses the first
/// `TESTBENCH_SAMPLE` vectors of the verification sample (spec 04).
pub const TESTBENCH_EXHAUSTIVE_BITS: u32 = 20;
pub const TESTBENCH_SAMPLE: usize = 4096;
/// Default name of the top entity (spec 06).
pub const DEFAULT_NAME: &str = "dotree_circuito";
/// Suffix of the behavioral entity (VHD-10); the same in both languages, like every
/// identifier (VHD-06).
pub const BEHAVIORAL_SUFFIX: &str = "_comportamental";
/// Suffix of the DE2 board top (PLA-01).
pub const BOARD_SUFFIX: &str = "_de2";
/// Largest coefficient written as a VHDL-93 `integer` literal; above, a bit string.
const MAX_INTEGER: u64 = (1 << 31) - 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VhdlFile {
    pub name: String,
    pub contents: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VhdlError {
    /// The circuit is not complete yet (VHD-07).
    NotComplete,
    /// The entity name is not a usable VHDL identifier, or clashes with a design name.
    InvalidName,
}

/// VHDL name of the input port of variable `var`. `R` is the output, so an input variable
/// named `R` becomes `R_IN`.
pub fn port_name(var: char) -> String {
    if var == 'R' {
        "R_IN".to_string()
    } else {
        var.to_string()
    }
}

/// Generates the five files (four without HAs) for `netlist` (VHD-01 to VHD-10).
pub fn generate(
    matrix: &DotMatrix,
    netlist: &Netlist,
    name: &str,
    language: Language,
) -> Result<Vec<VhdlFile>, VhdlError> {
    if !netlist.complete {
        return Err(VhdlError::NotComplete);
    }
    if !is_valid_name(name, netlist) {
        return Err(VhdlError::InvalidName);
    }
    let g = Gen {
        m: matrix,
        n: netlist,
        name,
        lang: language,
    };
    let used = |k: CellKind| netlist.cells.iter().any(|c| c.kind == k);
    let parts = Parts {
        ha: used(CellKind::Ha),
        // The 31:5 is built of two 15:4, and the 15:4 of two 7:3.
        c73: used(CellKind::C73) || used(CellKind::C154) || used(CellKind::C315),
        c154: used(CellKind::C154) || used(CellKind::C315),
        c315: used(CellKind::C315),
    };
    let mut files = vec![VhdlFile {
        name: "full_adder.vhd".into(),
        contents: g.full_adder(),
    }];
    if parts.ha {
        files.push(VhdlFile {
            name: "half_adder.vhd".into(),
            contents: g.half_adder(),
        });
    }
    if parts.c73 {
        files.push(VhdlFile {
            name: "counter_7_3.vhd".into(),
            contents: g.counter_7_3(),
        });
    }
    if parts.c154 {
        files.push(VhdlFile {
            name: "counter_15_4.vhd".into(),
            contents: g.counter_15_4(),
        });
    }
    if parts.c315 {
        files.push(VhdlFile {
            name: "counter_31_5.vhd".into(),
            contents: g.counter_31_5(),
        });
    }
    files.push(VhdlFile {
        name: format!("{name}.vhd"),
        contents: g.top(parts),
    });
    files.push(VhdlFile {
        name: format!("{name}{BEHAVIORAL_SUFFIX}.vhd"),
        contents: g.behavioral(),
    });
    files.push(VhdlFile {
        name: format!("tb_{name}.vhd"),
        contents: g.testbench(),
    });
    if board::fits(netlist).is_ok() {
        let sources: Vec<String> = files
            .iter()
            .map(|f| f.name.clone())
            .filter(|f| !f.starts_with("tb_"))
            .chain(std::iter::once(format!("{name}{BOARD_SUFFIX}.vhd")))
            .collect();
        files.push(VhdlFile {
            name: format!("{name}{BOARD_SUFFIX}.vhd"),
            contents: g.board_top(),
        });
        files.push(VhdlFile {
            name: format!("tb_{name}{BOARD_SUFFIX}.vhd"),
            contents: g.board_testbench(),
        });
        files.push(VhdlFile {
            name: format!("{name}.qpf"),
            contents: g.qpf(),
        });
        files.push(VhdlFile {
            name: format!("{name}.qsf"),
            contents: g.qsf(&sources),
        });
    }
    Ok(files)
}

const RESERVED: &[&str] = &[
    "abs",
    "access",
    "after",
    "alias",
    "all",
    "and",
    "architecture",
    "array",
    "assert",
    "attribute",
    "begin",
    "block",
    "body",
    "buffer",
    "bus",
    "case",
    "component",
    "configuration",
    "constant",
    "disconnect",
    "downto",
    "else",
    "elsif",
    "end",
    "entity",
    "exit",
    "file",
    "for",
    "function",
    "generate",
    "generic",
    "group",
    "guarded",
    "if",
    "impure",
    "in",
    "inertial",
    "inout",
    "is",
    "label",
    "library",
    "linkage",
    "literal",
    "loop",
    "map",
    "mod",
    "nand",
    "new",
    "next",
    "nor",
    "not",
    "null",
    "of",
    "on",
    "open",
    "or",
    "others",
    "out",
    "package",
    "port",
    "postponed",
    "procedure",
    "process",
    "pure",
    "range",
    "record",
    "register",
    "reject",
    "rem",
    "report",
    "return",
    "rol",
    "ror",
    "select",
    "severity",
    "signal",
    "shared",
    "sla",
    "sll",
    "sra",
    "srl",
    "subtype",
    "then",
    "to",
    "transport",
    "type",
    "unaffected",
    "units",
    "until",
    "use",
    "variable",
    "wait",
    "when",
    "while",
    "with",
    "xnor",
    "xor",
];

/// A VHDL-93 basic identifier that is not reserved and does not clash with any name of the
/// design (ports, signals, instances, components), case-insensitively.
fn is_valid_name(name: &str, n: &Netlist) -> bool {
    let b = name.as_bytes();
    let basic = !b.is_empty()
        && b[0].is_ascii_alphabetic()
        && b.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'_')
        && !name.contains("__")
        && !name.ends_with('_');
    if !basic {
        return false;
    }
    let lower = name.to_ascii_lowercase();
    // The board top (PLA-07) uses `dut`, `seg7` and the board ports in every design.
    let mut taken: BTreeSet<String> = [
        "r",
        "full_adder",
        "half_adder",
        "counter_7_3",
        "counter_15_4",
        "counter_31_5",
        "dut",
        "seg7",
        "sw",
        "ledr",
        "hex0",
        "hex1",
        "hex2",
        "hex3",
        "hex4",
        "hex5",
        "hex6",
        "hex7",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    taken.extend(
        n.variables
            .iter()
            .map(|&(v, _)| port_name(v).to_ascii_lowercase()),
    );
    taken.extend(n.signals.iter().map(|s| s.ident()));
    for c in &n.cells {
        taken.extend(c.outputs().into_iter().map(|w| n.ident(w)));
        taken.insert(c.kind.instance(c.number).to_ascii_lowercase());
    }
    !RESERVED.contains(&lower.as_str()) && !taken.contains(&lower)
}

/// The counters, in the order of the metrics line and the costs line of the header.
const COUNTERS: [(CellKind, &str); 3] = [
    (CellKind::C73, "7:3"),
    (CellKind::C154, "15:4"),
    (CellKind::C315, "31:5"),
];

/// Components the top declares besides `full_adder`.
#[derive(Debug, Clone, Copy)]
struct Parts {
    ha: bool,
    c73: bool,
    c154: bool,
    c315: bool,
}

/// Where the measured sets and the architectures they pick are documented (ADR 0006).
pub const STUDY_URL: &str = "https://github.com/psiagoleal/dotree/blob/main/docs/estudos/contadores-por-tecnologia/README.md";

/// The name of a measured set in the VHDL, ASCII.
fn profile_name(p: CostProfile, pt: bool) -> &'static str {
    match (p, pt) {
        (CostProfile::AsicSky130, true) => "ASIC sky130, rapido",
        (CostProfile::AsicSky130, false) => "ASIC sky130, fast",
        (CostProfile::FpgaLut6, _) => "FPGA LUT6",
        (CostProfile::FpgaLut4, _) => "FPGA LUT4",
        (CostProfile::QuartusDe2, _) => "Quartus DE2",
    }
}

const FA_COMPONENT: &str = "    component full_adder is\n        port (x, y, z : in std_logic; s, k : out std_logic);\n    end component full_adder;\n";
const C73_COMPONENT: &str = "    component counter_7_3 is\n        port (x0, x1, x2, x3, x4, x5, x6 : in std_logic; y0, y1, y2 : out std_logic);\n    end component counter_7_3;\n";

/// Declaration of a counter `counter_<m>_<n>` with ports `x0`…`x<m-1>` and `y0`…`y<n-1>`.
fn counter_component(m: usize, n: usize) -> String {
    let xs: Vec<String> = (0..m).map(|i| format!("x{i}")).collect();
    let ys: Vec<String> = (0..n).map(|i| format!("y{i}")).collect();
    format!(
        "    component counter_{m}_{n} is\n        port ({} : in std_logic; {} : out std_logic);\n    end component counter_{m}_{n};\n",
        xs.join(", "),
        ys.join(", ")
    )
}

struct Gen<'a> {
    m: &'a DotMatrix,
    n: &'a Netlist,
    name: &'a str,
    lang: Language,
}

impl Gen<'_> {
    fn t<'s>(&self, pt: &'s str, en: &'s str) -> &'s str {
        match self.lang {
            Language::PtBr => pt,
            Language::En => en,
        }
    }

    /// A value in hundredths (`Time` or area) as text: "6", "14.5" ("14,5" in Portuguese).
    fn hundredths(&self, h: u32) -> String {
        let text = Time(h).to_string();
        if self.lang == Language::PtBr {
            text.replace('.', ",")
        } else {
            text
        }
    }

    fn full_adder(&self) -> String {
        format!(
            "-- full_adder - {}: s = x xor y xor z; k = {}(x, y, z)\n\
             library ieee;\nuse ieee.std_logic_1164.all;\n\n\
             entity full_adder is\n    port (\n        x, y, z : in  std_logic;\n        s, k    : out std_logic\n    );\nend full_adder;\n\n\
             architecture rtl of full_adder is\nbegin\n    s <= x xor y xor z;\n    k <= (x and y) or (x and z) or (y and z);\nend architecture rtl;\n",
            self.t("somador completo (FA)", "full adder (FA)"),
            self.t("maioria", "majority"),
        )
    }

    /// The 7:3 counter (ADR 0005). Its architecture follows the measured set in force, so
    /// the VHDL is the circuit that was measured (VHD-12, ADR 0006): without one, the FA
    /// network (4 FA, 3 deep); with the ASIC set, the thermometer without FA; with an FPGA
    /// set, the function alone, which the LUT mapper fits best.
    fn counter_7_3(&self) -> String {
        let profile = self.n.costs.profile;
        let pt = self.lang == Language::PtBr;
        let how = match profile {
            None => self
                .t(
                    "4 full_adder, 3 em serie (ADR 0005 do dotree)",
                    "4 full_adder, 3 in series (dotree ADR 0005)",
                )
                .to_string(),
            Some(p @ CostProfile::AsicSky130) => format!(
                "{} {}
-- {STUDY_URL}",
                self.t(
                    "sem full_adder, por codigo termometro: a arquitetura medida para os custos",
                    "without full_adder, by thermometer code: the architecture measured for the costs"
                ),
                profile_name(p, pt),
            ),
            Some(p) => format!(
                "{} {}
-- {STUDY_URL}",
                self.t(
                    "so a funcao, para o mapeador de LUTs: a arquitetura medida para os custos",
                    "the function alone, for the LUT mapper: the architecture measured for the costs"
                ),
                profile_name(p, pt),
            ),
        };
        let mut o = format!(
            "-- counter_7_3 - {}\n-- {how}\n",
            self.t(
                "contador 7:3: y2 y1 y0 = numero de entradas x em 1",
                "7:3 counter: y2 y1 y0 = number of inputs x at 1"
            ),
        );
        let entity = "entity counter_7_3 is\n    port (\n        x0, x1, x2, x3, x4, x5, x6 : in  std_logic;\n        y0, y1, y2                 : out std_logic\n    );\nend counter_7_3;\n\n";
        match profile {
            None => {
                o.push_str("library ieee;\nuse ieee.std_logic_1164.all;\nuse work.all;\n\n");
                o.push_str(entity);
                o.push_str("architecture structural of counter_7_3 is\n");
                o.push_str(FA_COMPONENT);
                o.push_str(
                    "    signal s1, k1, s2, k2, k3 : std_logic;\nbegin\n\
                     \x20   FA1 : full_adder port map (x => x0, y => x1, z => x2, s => s1, k => k1);\n\
                     \x20   FA2 : full_adder port map (x => x3, y => x4, z => x5, s => s2, k => k2);\n\
                     \x20   FA3 : full_adder port map (x => s1, y => s2, z => x6, s => y0, k => k3);\n\
                     \x20   FA4 : full_adder port map (x => k1, y => k2, z => k3, s => y1, k => y2);\n\
                     end architecture structural;\n",
                );
            }
            Some(CostProfile::AsicSky130) => {
                o.push_str("library ieee;\nuse ieee.std_logic_1164.all;\n\n");
                o.push_str(entity);
                let _ = writeln!(
                    o,
                    "-- {}\n-- {}",
                    self.t(
                        "aK = pelo menos K de x0..x3 em 1; bK = pelo menos K de x4..x6 em 1;",
                        "aK = at least K of x0..x3 at 1; bK = at least K of x4..x6 at 1;"
                    ),
                    self.t(
                        "tK = pelo menos K das 7 em 1 = OU de aI e bJ com I + J = K",
                        "tK = at least K of the 7 at 1 = OR of aI and bJ with I + J = K"
                    ),
                );
                o.push_str(
                    "architecture termometro of counter_7_3 is\n\
                     \x20   signal p, q, o, a1, a2, a3, a4, b1, b2, b3, t2, t4, t6 : std_logic;\n\
                     begin\n\
                     \x20   p  <= x0 and x1;\n\
                     \x20   q  <= x2 and x3;\n\
                     \x20   o  <= (x0 or x1) and (x2 or x3);\n\
                     \x20   a1 <= x0 or x1 or x2 or x3;\n\
                     \x20   a2 <= p or q or o;\n\
                     \x20   a3 <= (p and (x2 or x3)) or (q and (x0 or x1));\n\
                     \x20   a4 <= p and q;\n\
                     \x20   b1 <= x4 or x5 or x6;\n\
                     \x20   b2 <= (x4 and x5) or (x4 and x6) or (x5 and x6);\n\
                     \x20   b3 <= x4 and x5 and x6;\n\
                     \x20   t2 <= a2 or (a1 and b1) or b2;\n\
                     \x20   t4 <= a4 or (a3 and b1) or (a2 and b2) or (a1 and b3);\n\
                     \x20   t6 <= (a4 and b2) or (a3 and b3);\n\
                     \x20   y0 <= x0 xor x1 xor x2 xor x3 xor x4 xor x5 xor x6;\n\
                     \x20   y1 <= (t2 and not t4) or t6;\n\
                     \x20   y2 <= t4;\n\
                     end architecture termometro;\n",
                );
            }
            Some(_) => {
                o.push_str(
                    "library ieee;\nuse ieee.std_logic_1164.all;\nuse ieee.numeric_std.all;\n\n",
                );
                o.push_str(entity);
                o.push_str(
                    "architecture funcional of counter_7_3 is\n\
                     \x20   function b(v : std_logic) return unsigned is\n\
                     \x20   begin\n\
                     \x20       if v = '1' then\n\
                     \x20           return to_unsigned(1, 3);\n\
                     \x20       end if;\n\
                     \x20       return to_unsigned(0, 3);\n\
                     \x20   end function b;\n\
                     \x20   signal c : unsigned(2 downto 0);\n\
                     begin\n\
                     \x20   c <= b(x0) + b(x1) + b(x2) + b(x3) + b(x4) + b(x5) + b(x6);\n\
                     \x20   y0 <= c(0);\n\
                     \x20   y1 <= c(1);\n\
                     \x20   y2 <= c(2);\n\
                     end architecture funcional;\n",
                );
            }
        }
        o
    }

    /// The 15:4 counter of ADR 0005: two 7:3 over fourteen inputs, then a 3-bit ripple
    /// adder of their counts with the fifteenth input as the incoming carry. 11 FA, 5 deep.
    fn counter_15_4(&self) -> String {
        let mut o = format!(
            "-- counter_15_4 - {}\n-- {}\n",
            self.t(
                "contador 15:4: y3 y2 y1 y0 = numero de entradas x em 1",
                "15:4 counter: y3 y2 y1 y0 = number of inputs x at 1"
            ),
            self.t(
                "2 counter_7_3 e 3 full_adder em serie (ADR 0005 do dotree)",
                "2 counter_7_3 and 3 full_adder in series (dotree ADR 0005)"
            )
        );
        let xs: Vec<String> = (0..15).map(|i| format!("x{i}")).collect();
        let _ = write!(
            o,
            "library ieee;\nuse ieee.std_logic_1164.all;\nuse work.all;\n\n\
             entity counter_15_4 is\n    port (\n        {} : in  std_logic;\n        y0, y1, y2, y3 : out std_logic\n    );\nend counter_15_4;\n\n\
             architecture structural of counter_15_4 is\n",
            xs.join(", ")
        );
        o.push_str(FA_COMPONENT);
        o.push_str(C73_COMPONENT);
        o.push_str("    signal a0, a1, a2, b0, b1, b2, c1, c2 : std_logic;\nbegin\n");
        for (label, from, out) in [("CA", 0, "a"), ("CB", 7, "b")] {
            let ins: Vec<String> = (0..7).map(|i| format!("x{i} => x{}", from + i)).collect();
            let _ = writeln!(
                o,
                "    {label} : counter_7_3 port map ({}, y0 => {out}0, y1 => {out}1, y2 => {out}2);",
                ins.join(", ")
            );
        }
        o.push_str(
            "    FA1 : full_adder port map (x => a0, y => b0, z => x14, s => y0, k => c1);\n\
             \x20   FA2 : full_adder port map (x => a1, y => b1, z => c1, s => y1, k => c2);\n\
             \x20   FA3 : full_adder port map (x => a2, y => b2, z => c2, s => y2, k => y3);\n\
             end architecture structural;\n",
        );
        o
    }

    /// The 31:5 counter of ADR 0005: two 15:4 over thirty inputs, then a 4-bit ripple
    /// adder of their counts with the 31st input as the incoming carry. 26 FA, 9 deep.
    fn counter_31_5(&self) -> String {
        let mut o = format!(
            "-- counter_31_5 - {}\n-- {}\n",
            self.t(
                "contador 31:5: y4 y3 y2 y1 y0 = numero de entradas x em 1",
                "31:5 counter: y4 y3 y2 y1 y0 = number of inputs x at 1"
            ),
            self.t(
                "2 counter_15_4 e 4 full_adder em serie (ADR 0005 do dotree)",
                "2 counter_15_4 and 4 full_adder in series (dotree ADR 0005)"
            )
        );
        let xs: Vec<String> = (0..31).map(|i| format!("x{i}")).collect();
        let _ = write!(
            o,
            "library ieee;\nuse ieee.std_logic_1164.all;\nuse work.all;\n\n\
             entity counter_31_5 is\n    port (\n        {} : in  std_logic;\n        y0, y1, y2, y3, y4 : out std_logic\n    );\nend counter_31_5;\n\n\
             architecture structural of counter_31_5 is\n",
            xs.join(", ")
        );
        o.push_str(FA_COMPONENT);
        o.push_str(&counter_component(15, 4));
        o.push_str("    signal a0, a1, a2, a3, b0, b1, b2, b3, c1, c2, c3 : std_logic;\nbegin\n");
        for (label, from, out) in [("CA", 0, "a"), ("CB", 15, "b")] {
            let ins: Vec<String> = (0..15).map(|i| format!("x{i} => x{}", from + i)).collect();
            let outs: Vec<String> = (0..4).map(|i| format!("y{i} => {out}{i}")).collect();
            let _ = writeln!(
                o,
                "    {label} : counter_15_4 port map ({}, {});",
                ins.join(", "),
                outs.join(", ")
            );
        }
        o.push_str(
            "    FA1 : full_adder port map (x => a0, y => b0, z => x30, s => y0, k => c1);\n\
             \x20   FA2 : full_adder port map (x => a1, y => b1, z => c1, s => y1, k => c2);\n\
             \x20   FA3 : full_adder port map (x => a2, y => b2, z => c2, s => y2, k => c3);\n\
             \x20   FA4 : full_adder port map (x => a3, y => b3, z => c3, s => y3, k => y4);\n\
             end architecture structural;\n",
        );
        o
    }

    fn half_adder(&self) -> String {
        format!(
            "-- half_adder - {}: s = x xor y; k = x and y\n\
             library ieee;\nuse ieee.std_logic_1164.all;\n\n\
             entity half_adder is\n    port (\n        x, y : in  std_logic;\n        s, k : out std_logic\n    );\nend half_adder;\n\n\
             architecture rtl of half_adder is\nbegin\n    s <= x xor y;\n    k <= x and y;\nend architecture rtl;\n",
            self.t("meio-somador (HA)", "half adder (HA)"),
        )
    }

    fn expression(&self) -> String {
        Polynomial {
            terms: self.n.terms.clone(),
        }
        .to_string()
    }

    fn widths(&self) -> String {
        self.n
            .variables
            .iter()
            .map(|(v, w)| format!("{v} = {w}"))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// The entity declaration with the ports shared by the top and its behavioral twin.
    fn entity(&self, entity: &str) -> String {
        let mut o = format!("entity {entity} is\n    port (\n");
        for &(v, width) in &self.n.variables {
            let _ = writeln!(
                o,
                "        {} : in  std_logic_vector({} downto 0);",
                port_name(v),
                width - 1
            );
        }
        let _ = writeln!(
            o,
            "        R : out std_logic_vector({} downto 0)\n    );\nend {entity};\n",
            self.n.output_width - 1
        );
        o
    }

    /// A coefficient as an unsigned of `W` bits: `to_unsigned` while it fits a VHDL-93
    /// integer, a bit string beyond (the value is already reduced mod 2^W).
    fn coefficient(&self, c: u64) -> String {
        let w = self.n.output_width as usize;
        let c = if w >= 64 { c } else { c & ((1u64 << w) - 1) };
        if c <= MAX_INTEGER {
            format!("to_unsigned({c}, R_WIDTH)")
        } else {
            format!("unsigned'(\"{c:0w$b}\")")
        }
    }

    /// The behavioral twin of the top (VHD-10): the expression itself, in `numeric_std`,
    /// with every product and the sum reduced to W bits, as the testbench computes it.
    fn behavioral(&self) -> String {
        let n = self.n;
        let entity = format!("{}{BEHAVIORAL_SUFFIX}", self.name);
        let mut o = String::new();
        let _ = writeln!(
            o,
            "-- {entity} - {} (https://psiagoleal.github.io/dotree/)",
            self.t(
                "versao comportamental gerada pelo dotree",
                "behavioral version generated by dotree"
            )
        );
        let _ = writeln!(
            o,
            "-- {}: R = {}",
            self.t("Expressao", "Expression"),
            self.expression()
        );
        let _ = writeln!(
            o,
            "-- {}: {} bits; {} R {} {} bits",
            self.t("Larguras", "Widths"),
            self.widths(),
            self.t("saida", "output"),
            self.t("com", "with"),
            n.output_width
        );
        let _ = writeln!(
            o,
            "-- {} {}{}",
            self.t("Mesmas portas de", "Same ports as"),
            self.name,
            self.t(
                "; o sintetizador escolhe o circuito (para comparar com o estrutural).",
                "; the synthesizer chooses the circuit (to compare with the structural one)."
            )
        );
        o.push_str("\nlibrary ieee;\nuse ieee.std_logic_1164.all;\nuse ieee.numeric_std.all;\n\n");
        o.push_str(&self.entity(&entity));
        let _ = writeln!(o, "architecture comportamental of {entity} is");
        // Not `W`: VHDL ignores case, and a variable `W` is a port of the same name.
        let _ = writeln!(o, "    constant R_WIDTH : natural := {};", n.output_width);
        o.push_str("begin\n    R <= std_logic_vector(\n");
        for (i, t) in n.terms.iter().enumerate() {
            let mut factors: Vec<String> = Vec::new();
            if t.coefficient != 1 || t.vars.is_empty() {
                factors.push(self.coefficient(t.coefficient));
            }
            factors.extend(
                t.vars
                    .iter()
                    .map(|&v| format!("resize(unsigned({}), R_WIDTH)", port_name(v))),
            );
            let mut term = factors[0].clone();
            for f in &factors[1..] {
                term = format!("resize({term} * {f}, R_WIDTH)");
            }
            let lead = if i == 0 { "      " } else { "    + " };
            let _ = writeln!(o, "        {lead}{term}");
        }
        o.push_str("    );\nend architecture comportamental;\n");
        o
    }

    fn top(&self, parts: Parts) -> String {
        let n = self.n;
        let w = n.output_width;
        let mut o = String::new();
        let (fa, ha) = n.cell_counts();
        // Counters are listed only when used, so headers without them do not change.
        let counters: String = COUNTERS
            .into_iter()
            .filter(|&(k, _)| n.count(k) > 0)
            .map(|(k, name)| format!(", {} {name}", n.count(k)))
            .collect();

        // ---- header (VHD-03)
        let _ = writeln!(
            o,
            "-- {} - {} (https://psiagoleal.github.io/dotree/)",
            self.name,
            self.t("gerado pelo dotree", "generated by dotree")
        );
        let _ = writeln!(
            o,
            "-- {}: R = {}",
            self.t("Expressao", "Expression"),
            self.expression()
        );
        let _ = writeln!(
            o,
            "-- {}: {} bits; {} R {} {w} bits",
            self.t("Larguras", "Widths"),
            self.widths(),
            self.t("saida", "output"),
            self.t("com", "with")
        );
        let _ = writeln!(
            o,
            "-- {}:",
            self.t("Matriz de pontos (nivel 0)", "Dot matrix (level 0)")
        );
        for col in (0..w).rev() {
            let dots: Vec<String> = self
                .m
                .dots
                .iter()
                .filter(|d| d.column == col)
                .map(|d| self.m.signals[d.signal].ident())
                .collect();
            let _ = writeln!(o, "--   2^{col} : {}", dots.join(" ")).map(|_| ());
        }
        // MT-58: the units of the costs, relative to the FA or absolute.
        let (area_unit, delay_unit) = match n.costs.units {
            None => ("A_FA", "T_FA"),
            Some(CostUnits::GatesNs) => (self.t("portas", "gates"), "ns"),
            Some(CostUnits::LeNs) => ("LE", "ns"),
        };
        let _ = writeln!(
            o,
            "-- {}: {fa} FA, {ha} HA{counters}, {} AND; {} {} {area_unit}; {} {} {delay_unit}",
            self.t("Metricas", "Metrics"),
            n.and_gates(),
            self.t("area", "area"),
            self.hundredths(n.area()),
            self.t("atraso", "delay"),
            self.hundredths(n.delay().0),
        );
        // Other costs than the convention of spec 00 are stated, so the metrics can be
        // checked (GER-12).
        let c = n.costs;
        if let Some(p) = c.profile {
            let _ = writeln!(
                o,
                "-- {}: {}, {} ({STUDY_URL})",
                self.t("Custos", "Costs"),
                profile_name(p, self.lang == Language::PtBr),
                self.t("medidos por sintese", "measured by synthesis"),
            );
        }
        if c != Costs::default() {
            let mut line = format!(
                "-- {}: FA {} {area_unit}, {} {delay_unit}; HA {} {area_unit}, {} {delay_unit}",
                self.t("Custos", "Costs"),
                self.hundredths(c.fa_area),
                self.hundredths(c.fa_delay),
                self.hundredths(c.ha_area),
                self.hundredths(c.ha_delay),
            );
            for (k, name) in COUNTERS {
                if n.count(k) > 0 {
                    let _ = write!(
                        line,
                        "; {name} {} {area_unit}, {} {delay_unit}",
                        self.hundredths(c.area(k)),
                        self.hundredths(c.delay(k).0)
                    );
                }
            }
            let _ = writeln!(o, "{line}");
        }
        // `use work.all` makes full_adder and half_adder directly visible, which VHDL-93
        // requires for the default binding of their components (GHDL follows it strictly).
        o.push_str("\nlibrary ieee;\nuse ieee.std_logic_1164.all;\nuse work.all;\n\n");

        // ---- entity
        o.push_str(&self.entity(self.name));

        // ---- architecture
        let _ = writeln!(o, "architecture structural of {} is", self.name);
        o.push_str(FA_COMPONENT);
        if parts.ha {
            o.push_str("    component half_adder is\n        port (x, y : in std_logic; s, k : out std_logic);\n    end component half_adder;\n");
        }
        if n.count(CellKind::C73) > 0 {
            o.push_str(C73_COMPONENT);
        }
        // The top declares only what it instantiates.
        if n.count(CellKind::C154) > 0 {
            o.push_str(&counter_component(15, 4));
        }
        if parts.c315 {
            o.push_str(&counter_component(31, 5));
        }
        let _ = writeln!(
            o,
            "\n    -- {}",
            self.t(
                "bits de entrada e produtos parciais",
                "input bits and partial products"
            )
        );
        for s in &n.signals {
            let _ = writeln!(o, "    signal {} : std_logic;", s.ident());
        }
        let _ = writeln!(
            o,
            "    -- {}",
            self.t(
                "saidas das celulas (soma s, vai-um k)",
                "cell outputs (sum s, carry k)"
            )
        );
        for c in &n.cells {
            for w in c.outputs() {
                let _ = writeln!(o, "    signal {} : std_logic;", n.ident(w));
            }
        }
        o.push_str("begin\n");
        let _ = writeln!(
            o,
            "    -- {}",
            self.t("bits de entrada e portas AND", "input bits and AND gates")
        );
        for s in &n.signals {
            let rhs: Vec<String> = s
                .factors
                .iter()
                .map(|f| format!("{}({})", port_name(f.var), f.bit))
                .collect();
            // The fixed dots of the constant (EXP-15) are the wire `one`, tied to '1'.
            let rhs = if rhs.is_empty() {
                "'1'".to_string()
            } else {
                rhs.join(" and ")
            };
            let _ = writeln!(o, "    {} <= {rhs};", s.ident());
        }
        let mut level = None;
        for c in &n.cells {
            let this = if c.cpa { None } else { Some(c.level) };
            if level != Some(this) {
                level = Some(this);
                let _ = match this {
                    Some(l) => writeln!(
                        o,
                        "\n    -- {} {l}",
                        self.t("celulas formadas sobre o nivel", "cells formed over level")
                    ),
                    None => writeln!(
                        o,
                        "\n    -- CPA ({})",
                        self.t("propagacao de vai-um", "ripple carry")
                    ),
                };
            }
            let (comp, ins, outs): (&str, Vec<String>, Vec<String>) = match c.kind {
                CellKind::Fa => ("full_adder", names(&["x", "y", "z"]), names(&["s", "k"])),
                CellKind::Ha => ("half_adder", names(&["x", "y"]), names(&["s", "k"])),
                CellKind::C73 => ("counter_7_3", numbered("x", 7), numbered("y", 3)),
                CellKind::C154 => ("counter_15_4", numbered("x", 15), numbered("y", 4)),
                CellKind::C315 => ("counter_31_5", numbered("x", 31), numbered("y", 5)),
            };
            let mut map: Vec<String> = ins
                .iter()
                .zip(&c.inputs)
                .map(|(f, &wire)| format!("{f} => {}", n.ident(wire)))
                .collect();
            // Outputs dropped at or beyond W (CMP-09) are left open.
            let driven = c.outputs();
            map.extend(outs.iter().enumerate().map(|(i, f)| {
                let to = driven.get(i).map_or("open".into(), |&w| n.ident(w));
                format!("{f} => {to}")
            }));
            let _ = writeln!(
                o,
                "    {} : {comp} port map ({});  -- 2^{}",
                c.kind.instance(c.number),
                map.join(", "),
                c.column
            );
        }
        let _ = writeln!(o, "\n    -- {}", self.t("resultado", "result"));
        for (j, wire) in n.result.iter().enumerate() {
            let rhs = wire.map_or("'0'".to_string(), |w: Wire| n.ident(w));
            let _ = writeln!(o, "    R({j}) <= {rhs};");
        }
        o.push_str("end architecture structural;\n");
        o
    }

    /// Testbench lines that compute `expected`, R mod 2^W, from the input signals.
    fn expected_lines(&self) -> String {
        let w = self.n.output_width as usize;
        let n = self.n;
        let mut o = String::from("            expected := (others => '0');\n");
        let mask: u128 = if w >= 128 {
            u128::MAX
        } else {
            (1u128 << w) - 1
        };
        for t in &n.terms {
            let coef = u128::from(t.coefficient) & mask;
            let _ = writeln!(o, "            term := \"{coef:0w$b}\";");
            for v in &t.vars {
                let _ = writeln!(
                    o,
                    "            term := resize(term * resize(unsigned({}), {w}), {w});",
                    port_name(*v)
                );
            }
            o.push_str("            expected := expected + term;\n");
        }
        o
    }

    /// Which switches drive each variable, in the packing order of the testbench vectors
    /// (PLA-02): `(variable, "SW(hi downto lo)")`.
    fn switches(&self) -> Vec<(char, String)> {
        let offsets = self.n.offsets();
        self.n
            .variables
            .iter()
            .map(|&(v, w)| {
                let lo = offsets[&v];
                (v, format!("SW({} downto {lo})", lo + w - 1))
            })
            .collect()
    }

    /// Displays that show R: one hexadecimal digit per 4 bits (PLA-04).
    fn digits(&self) -> u32 {
        self.n.output_width.div_ceil(4)
    }

    /// The DE2 top (PLA-02 to PLA-04): switches into the structural top, R onto the red LEDs
    /// and, in hexadecimal, onto the seven-segment displays.
    fn board_top(&self) -> String {
        let n = self.n;
        let w = n.output_width;
        let entity = format!("{}{BOARD_SUFFIX}", self.name);
        let mut o = String::new();
        let _ = writeln!(
            o,
            "-- {entity} - {} (https://psiagoleal.github.io/dotree/)",
            self.t(
                "topo para a placa DE2 gerado pelo dotree",
                "DE2 board top generated by dotree"
            )
        );
        let _ = writeln!(
            o,
            "-- {}: R = {}",
            self.t("Expressao", "Expression"),
            self.expression()
        );
        let used = n.input_bits();
        let sw: Vec<String> = self
            .switches()
            .iter()
            .map(|(v, s)| format!("{v} = {s}"))
            .collect();
        let _ = writeln!(
            o,
            "-- {}: {}{}",
            self.t("Chaves", "Switches"),
            sw.join(", "),
            if used < MAX_INPUT_BITS {
                format!(
                    "; SW({} downto {used}) {}",
                    MAX_INPUT_BITS - 1,
                    self.t("sem uso", "unused")
                )
            } else {
                String::new()
            }
        );
        let shown = w.min(LEDS);
        let displays: Vec<String> = (0..self.digits())
            .rev()
            .map(|d| format!("HEX{d}"))
            .collect();
        let _ = writeln!(
            o,
            "-- {}: R ({w} bits) {} LEDR({} downto 0) {} {}",
            self.t("Resultado", "Result"),
            self.t("em", "on"),
            shown - 1,
            self.t("e em hexadecimal em", "and in hexadecimal on"),
            displays.join(" ")
        );
        let _ = writeln!(
            o,
            "-- {}: {}.qpf (Cyclone II EP2C35F672C6)",
            self.t("Projeto do Quartus", "Quartus project"),
            self.name
        );
        let _ = writeln!(
            o,
            "-- {} {}{BEHAVIORAL_SUFFIX} {}",
            self.t(
                "Para sintetizar a versao comportamental, troque o nome do componente e da instancia por",
                "To synthesize the behavioral version, rename the component and the instance to"
            ),
            self.name,
            self.t("(mesmas portas).", "(same ports).")
        );
        o.push_str("\nlibrary ieee;\nuse ieee.std_logic_1164.all;\nuse work.all;\n\n");
        let _ = writeln!(o, "entity {entity} is\n    port (");
        let _ = writeln!(
            o,
            "        SW   : in  std_logic_vector({} downto 0);",
            MAX_INPUT_BITS - 1
        );
        let _ = writeln!(
            o,
            "        LEDR : out std_logic_vector({} downto 0);",
            LEDS - 1
        );
        for h in 0..DISPLAYS {
            let end = if h + 1 == DISPLAYS { "" } else { ";" };
            let _ = writeln!(o, "        HEX{h} : out std_logic_vector(6 downto 0){end}");
        }
        let _ = writeln!(o, "    );\nend {entity};\n");

        let _ = writeln!(o, "architecture placa of {entity} is");
        let ports: Vec<String> = n
            .variables
            .iter()
            .map(|&(v, width)| {
                format!(
                    "{} : in std_logic_vector({} downto 0)",
                    port_name(v),
                    width - 1
                )
            })
            .chain(std::iter::once(format!(
                "R : out std_logic_vector({} downto 0)",
                w - 1
            )))
            .collect();
        let _ = writeln!(
            o,
            "    component {0} is\n        port ({1});\n    end component {0};\n",
            self.name,
            ports.join("; ")
        );
        let _ = writeln!(
            o,
            "    -- {}",
            self.t(
                "segmentos de um digito hexadecimal: bit i = segmento a+i, ativo em nivel baixo",
                "segments of a hexadecimal digit: bit i = segment a+i, active low"
            )
        );
        o.push_str("    subtype nibble is std_logic_vector(3 downto 0);\n");
        o.push_str("    function seg7(d : nibble) return std_logic_vector is\n    begin\n        case d is\n");
        for (d, segs) in SEGMENTS.iter().enumerate() {
            let _ = writeln!(o, "            when \"{d:04b}\" => return \"{segs:07b}\";");
        }
        o.push_str("            when others => return \"1111111\";\n        end case;\n    end function seg7;\n\n");
        let _ = writeln!(o, "    signal R : std_logic_vector({} downto 0);", w - 1);
        o.push_str("begin\n");
        let map: Vec<String> = self
            .switches()
            .iter()
            .map(|(v, s)| format!("{} => {s}", port_name(*v)))
            .chain(std::iter::once("R => R".to_string()))
            .collect();
        let _ = writeln!(
            o,
            "    dut : {} port map ({});\n",
            self.name,
            map.join(", ")
        );
        if w == LEDS {
            o.push_str("    LEDR <= R;\n");
        } else if w > LEDS {
            let _ = writeln!(o, "    LEDR <= R({} downto 0);", LEDS - 1);
        } else {
            let _ = writeln!(o, "    LEDR({} downto 0) <= R;", w - 1);
            let _ = writeln!(o, "    LEDR({} downto {w}) <= (others => '0');", LEDS - 1);
        }
        o.push('\n');
        for d in 0..DISPLAYS {
            let lo = 4 * d;
            if d < self.digits() {
                let hi = (lo + 3).min(w - 1);
                let pad = lo + 3 - hi;
                let bits = format!("R({hi} downto {lo})");
                let arg = if pad == 0 {
                    bits
                } else {
                    format!("\"{}\" & {bits}", "0".repeat(pad as usize))
                };
                let _ = writeln!(o, "    HEX{d} <= seg7({arg});");
            } else {
                let _ = writeln!(o, "    HEX{d} <= (others => '1');");
            }
        }
        o.push_str("end architecture placa;\n");
        o
    }

    /// The board testbench (PLA-06): every combination of the used switches, checking the
    /// LEDs and every display against the expression.
    fn board_testbench(&self) -> String {
        let n = self.n;
        let w = n.output_width as usize;
        let bits = n.input_bits();
        let total: u64 = 1 << bits;
        let entity = format!("{}{BOARD_SUFFIX}", self.name);
        let tb = format!("tb_{entity}");
        let mut o = String::new();
        let _ = writeln!(
            o,
            "-- {tb} - {} (https://psiagoleal.github.io/dotree/)",
            self.t(
                "testbench da placa DE2 gerado pelo dotree",
                "DE2 board testbench generated by dotree"
            )
        );
        let _ = writeln!(
            o,
            "-- {}: R = {} {} LEDR {} HEX0-HEX7, {} {total} {}",
            self.t("Confere", "Checks"),
            self.expression(),
            self.t("em", "on"),
            self.t("e", "and"),
            self.t("para todas as", "for all"),
            self.t("combinacoes das chaves", "switch combinations")
        );
        o.push_str("library ieee;\nuse ieee.std_logic_1164.all;\nuse ieee.numeric_std.all;\n\n");
        let _ = writeln!(o, "entity {tb} is\nend {tb};\n");
        let _ = writeln!(o, "architecture test of {tb} is");
        let _ = writeln!(
            o,
            "    signal SW   : std_logic_vector({} downto 0) := (others => '0');",
            MAX_INPUT_BITS - 1
        );
        let _ = writeln!(
            o,
            "    signal LEDR : std_logic_vector({} downto 0);",
            LEDS - 1
        );
        let hex: Vec<String> = (0..DISPLAYS).map(|h| format!("HEX{h}")).collect();
        let _ = writeln!(
            o,
            "    signal {} : std_logic_vector(6 downto 0);",
            hex.join(", ")
        );
        for &(v, width) in &n.variables {
            let _ = writeln!(
                o,
                "    signal {} : std_logic_vector({} downto 0);",
                port_name(v),
                width - 1
            );
        }
        o.push_str("    type segments_t is array (0 to 15) of std_logic_vector(6 downto 0);\n");
        let segs: Vec<String> = SEGMENTS.iter().map(|s| format!("\"{s:07b}\"")).collect();
        let _ = writeln!(
            o,
            "    constant SEGS : segments_t := ({});",
            segs.join(", ")
        );
        o.push_str("    constant OFF : std_logic_vector(6 downto 0) := \"1111111\";\n");
        o.push_str(TO_BIN);
        o.push_str("begin\n");
        let map: Vec<String> = std::iter::once("SW => SW".to_string())
            .chain(std::iter::once("LEDR => LEDR".to_string()))
            .chain(hex.iter().map(|h| format!("{h} => {h}")))
            .collect();
        let _ = writeln!(
            o,
            "    dut : entity work.{entity} port map ({});\n",
            map.join(", ")
        );
        o.push_str("    stimulus : process\n");
        let _ = writeln!(
            o,
            "        variable vec      : std_logic_vector({} downto 0);",
            bits - 1
        );
        let _ = writeln!(
            o,
            "        variable expected : unsigned({} downto 0);",
            w - 1
        );
        let _ = writeln!(
            o,
            "        variable term     : unsigned({} downto 0);",
            w - 1
        );
        o.push_str("        variable wide     : unsigned(31 downto 0);\n");
        o.push_str("        variable ok       : boolean;\n");
        o.push_str("        variable errors   : natural := 0;\n    begin\n");
        let _ = writeln!(o, "        for idx in 0 to {} loop", total - 1);
        let _ = writeln!(
            o,
            "            vec := std_logic_vector(to_unsigned(idx, {bits}));"
        );
        let _ = writeln!(o, "            SW({} downto 0) <= vec;", bits - 1);
        let offsets = n.offsets();
        for &(v, width) in &n.variables {
            let lo = offsets[&v];
            let _ = writeln!(
                o,
                "            {} <= vec({} downto {lo});",
                port_name(v),
                lo + width - 1
            );
        }
        o.push_str("            wait for 10 ns;\n");
        o.push_str(&self.expected_lines());
        o.push_str("            wide := resize(expected, 32);\n");
        let _ = writeln!(
            o,
            "            ok := LEDR = std_logic_vector(resize(expected, {LEDS}));"
        );
        for d in 0..DISPLAYS {
            if d < self.digits() {
                let _ = writeln!(
                    o,
                    "            ok := ok and HEX{d} = SEGS(to_integer(wide({} downto {})));",
                    4 * d + 3,
                    4 * d
                );
            } else {
                let _ = writeln!(o, "            ok := ok and HEX{d} = OFF;");
            }
        }
        let label = self.t("PLACA", "BOARD");
        o.push_str("            if not ok then\n                errors := errors + 1;\n                if errors <= 10 then\n");
        let _ = writeln!(
            o,
            "                    report \"{label}: {}\" & integer'image(idx) & \": LEDR = \" & to_bin(LEDR) & \", {} \" & to_bin(std_logic_vector(expected)) & \", HEX0 = \" & to_bin(HEX0) severity error;",
            self.t("ERRO no vetor ", "ERROR at vector "),
            self.t("esperado R =", "expected R ="),
        );
        o.push_str("                end if;\n            end if;\n        end loop;\n");
        let _ = writeln!(
            o,
            "        if errors = 0 then\n            report \"{label}: {} {total} {}\" severity note;\n        else\n            report \"{label}: \" & integer'image(errors) & \" {}\" severity failure;\n        end if;",
            self.t("TODOS OS", "ALL"),
            self.t("CASOS CORRETOS", "CASES CORRECT"),
            self.t("CASOS ERRADOS", "CASES WRONG"),
        );
        o.push_str("        wait;\n    end process stimulus;\nend architecture test;\n");
        o
    }

    /// The Quartus II project file: its revision is the `.qsf` of the same name.
    fn qpf(&self) -> String {
        format!(
            "# {}.qpf - {} (https://psiagoleal.github.io/dotree/)\n\
             QUARTUS_VERSION = \"13.0\"\n\
             PROJECT_REVISION = \"{}\"\n",
            self.name,
            self.t(
                "projeto do Quartus II gerado pelo dotree",
                "Quartus II project generated by dotree"
            ),
            self.name
        )
    }

    /// The Quartus II settings (PLA-05): device, top, VHDL sources and the DE2 pins.
    fn qsf(&self, sources: &[String]) -> String {
        let mut o = String::new();
        let _ = writeln!(
            o,
            "# {}.qsf - {} (https://psiagoleal.github.io/dotree/)",
            self.name,
            self.t(
                "configuracao do Quartus II para a placa DE2 gerada pelo dotree",
                "Quartus II settings for the DE2 board generated by dotree"
            )
        );
        let _ = writeln!(
            o,
            "# {}",
            self.t(
                "Pinos: DE2 User Manual (Terasic), tabelas das chaves, LEDs e displays.",
                "Pins: DE2 User Manual (Terasic), tables of the switches, LEDs and displays."
            )
        );
        o.push_str("set_global_assignment -name FAMILY \"Cyclone II\"\n");
        o.push_str("set_global_assignment -name DEVICE EP2C35F672C6\n");
        let _ = writeln!(
            o,
            "set_global_assignment -name TOP_LEVEL_ENTITY {}{BOARD_SUFFIX}",
            self.name
        );
        o.push_str("set_global_assignment -name VHDL_INPUT_VERSION VHDL_1993\n");
        o.push_str("set_global_assignment -name RESERVE_ALL_UNUSED_PINS \"AS INPUT TRI-STATED\"\n");
        for f in sources {
            let _ = writeln!(o, "set_global_assignment -name VHDL_FILE {f}");
        }
        for (port, pin) in DE2_PINS {
            let _ = writeln!(o, "set_location_assignment {pin} -to {port}");
        }
        o
    }

    fn testbench(&self) -> String {
        let n = self.n;
        let w = n.output_width as usize;
        let bits = n.input_bits();
        let exhaustive = bits <= TESTBENCH_EXHAUSTIVE_BITS;
        let total: u64 = if exhaustive {
            1 << bits
        } else {
            TESTBENCH_SAMPLE as u64
        };
        let tb = format!("tb_{}", self.name);
        let mut o = String::new();

        let _ = writeln!(
            o,
            "-- {tb} - {} (https://psiagoleal.github.io/dotree/)",
            self.t(
                "testbench gerado pelo dotree",
                "testbench generated by dotree"
            )
        );
        let _ = writeln!(
            o,
            "-- {}: R = {}",
            self.t("Confere", "Checks"),
            self.expression()
        );
        let _ = if exhaustive {
            writeln!(
                o,
                "-- {} {total} {}",
                self.t("para todas as", "for all"),
                self.t("combinacoes de entrada", "input combinations")
            )
        } else {
            writeln!(
                o,
                "-- {} {total} {}",
                self.t("para", "for"),
                self.t(
                    "vetores da amostra do dotree (xorshift64*, semente 0x00D07EE5)",
                    "vectors of the dotree sample (xorshift64*, seed 0x00D07EE5)"
                )
            )
        };
        o.push_str("library ieee;\nuse ieee.std_logic_1164.all;\nuse ieee.numeric_std.all;\n\n");
        let _ = writeln!(o, "entity {tb} is\nend {tb};\n");
        let _ = writeln!(o, "architecture test of {tb} is");
        for &(v, width) in &n.variables {
            let _ = writeln!(
                o,
                "    signal {} : std_logic_vector({} downto 0);",
                port_name(v),
                width - 1
            );
        }
        let _ = writeln!(o, "    signal R : std_logic_vector({} downto 0);", w - 1);
        let _ = writeln!(
            o,
            "    signal R_COMP : std_logic_vector({} downto 0);",
            w - 1
        );
        if !exhaustive {
            let _ = writeln!(
                o,
                "    type vectors_t is array (0 to {}) of std_logic_vector({} downto 0);",
                TESTBENCH_SAMPLE - 1,
                bits - 1
            );
            let _ = writeln!(o, "    constant VECTORS : vectors_t := (");
            let vs = sample_vectors(bits, TESTBENCH_SAMPLE);
            for (i, v) in vs.iter().enumerate() {
                let sep = if i + 1 == vs.len() { "" } else { "," };
                let _ = writeln!(o, "        \"{v:0width$b}\"{sep}", width = bits as usize);
            }
            o.push_str("    );\n");
        }
        o.push_str(TO_BIN);
        o.push_str("begin\n");
        let ports = |r: &str| -> String {
            n.variables
                .iter()
                .map(|&(v, _)| format!("{0} => {0}", port_name(v)))
                .chain(std::iter::once(format!("R => {r}")))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let _ = writeln!(
            o,
            "    dut : entity work.{} port map ({});",
            self.name,
            ports("R")
        );
        let _ = writeln!(
            o,
            "    dut_comp : entity work.{}{BEHAVIORAL_SUFFIX} port map ({});\n",
            self.name,
            ports("R_COMP")
        );
        o.push_str("    stimulus : process\n");
        let _ = writeln!(
            o,
            "        variable vec         : std_logic_vector({} downto 0);",
            bits - 1
        );
        let _ = writeln!(
            o,
            "        variable expected    : unsigned({} downto 0);",
            w - 1
        );
        let _ = writeln!(
            o,
            "        variable term        : unsigned({} downto 0);",
            w - 1
        );
        o.push_str("        variable errors      : natural := 0;\n        variable errors_comp : natural := 0;\n    begin\n");
        if exhaustive {
            let _ = writeln!(o, "        for idx in 0 to {} loop", total - 1);
            let _ = writeln!(
                o,
                "            vec := std_logic_vector(to_unsigned(idx, {bits}));"
            );
        } else {
            o.push_str("        for idx in VECTORS'range loop\n            vec := VECTORS(idx);\n");
        }
        let offsets = n.offsets();
        for &(v, width) in &n.variables {
            let lo = offsets[&v];
            let _ = writeln!(
                o,
                "            {} <= vec({} downto {lo});",
                port_name(v),
                lo + width - 1
            );
        }
        o.push_str("            wait for 10 ns;\n");
        o.push_str(&self.expected_lines());
        let structural = self.t("ESTRUTURAL", "STRUCTURAL");
        let beh = self.t("COMPORTAMENTAL", "BEHAVIORAL");
        for (out, count, label) in [("R", "errors", structural), ("R_COMP", "errors_comp", beh)] {
            let _ = writeln!(
                o,
                "            if unsigned({out}) /= expected then\n                {count} := {count} + 1;\n                if {count} <= 10 then"
            );
            let _ = writeln!(
                o,
                "                    report \"{label}: {}\" & integer'image(idx) & \": R = \" & to_bin({out}) & \", {} \" & to_bin(std_logic_vector(expected)) severity error;",
                self.t("ERRO no vetor ", "ERROR at vector "),
                self.t("esperado", "expected"),
            );
            o.push_str("                end if;\n            end if;\n");
        }
        o.push_str("        end loop;\n");
        for (count, label) in [("errors", structural), ("errors_comp", beh)] {
            let _ = writeln!(
                o,
                "        if {count} = 0 then\n            report \"{label}: {} {total} {}\" severity note;\n        else\n            report \"{label}: \" & integer'image({count}) & \" {}\" severity error;\n        end if;",
                self.t("TODOS OS", "ALL"),
                self.t("CASOS CORRETOS", "CASES CORRECT"),
                self.t("CASOS ERRADOS", "CASES WRONG"),
            );
        }
        let _ = writeln!(
            o,
            "        assert errors + errors_comp = 0 report \"{}\" severity failure;",
            self.t("VERIFICACAO FALHOU", "VERIFICATION FAILED")
        );
        o.push_str("        wait;\n    end process stimulus;\nend architecture test;\n");
        o
    }
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

/// `x0, x1, …` for the ports of a counter.
fn numbered(prefix: &str, count: usize) -> Vec<String> {
    (0..count).map(|i| format!("{prefix}{i}")).collect()
}
