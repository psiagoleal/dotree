// Caminho relativo: app/core/src/reduce/mod.rs
//! Level-by-level reduction with FA and HA cells (spec 02; MT-5).
//!
//! The user forms cells over the current level; concluding the level numbers the cells
//! (column ascending, then formation order) and builds the next level from the unused points
//! plus the cells' outputs. Every successful action is undoable (CMP-03).

use std::cmp::Ordering;
use std::fmt;

use crate::matrix::DotMatrix;

/// Readiness time in hundredths of `T_FA`, so any configured delay stays exact (MT-45).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Time(pub u32);

impl Time {
    /// Value in `T_FA`, e.g. `Time(150).t_fa() == 1.5`.
    pub fn t_fa(self) -> f64 {
        f64::from(self.0) / 100.0
    }
}

impl fmt::Display for Time {
    /// "6", "1.5", "1.25": hundredths without trailing zeros.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (whole, part) = (self.0 / 100, self.0 % 100);
        if part == 0 {
            write!(f, "{whole}")
        } else if part % 10 == 0 {
            write!(f, "{whole}.{}", part / 10)
        } else {
            write!(f, "{whole}.{part:02}")
        }
    }
}

/// Area and delay of each cell in hundredths of `A_FA` and `T_FA` (GER-04, GER-12). The
/// default is the convention of spec 00: FA 1 and 1, HA 0.5 and 0.5. A counter without a
/// cost of its own costs what its internal FA network costs (ADR 0005).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Costs {
    pub fa_area: u32,
    pub fa_delay: u32,
    pub ha_area: u32,
    pub ha_delay: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub c73_area: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub c73_delay: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub c154_area: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub c154_delay: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub c315_area: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub c315_delay: Option<u32>,
    /// The measured set these costs are (MT-56, ADR 0006), so their origin is known and the
    /// VHDL can be the measured circuit (VHD-12). Valid only while the values are the set's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<CostProfile>,
    /// The units of the values (MT-58): none for hundredths of `A_FA` and `T_FA`, as
    /// before; otherwise hundredths of what a synthesis report gives. The metrics are sums
    /// of the cells either way, in the same units.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub units: Option<CostUnits>,
}

/// Absolute units of the costs (MT-58): area in logic gates of 2 inputs or in logic
/// elements (LE) of an FPGA, delay in nanoseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CostUnits {
    /// Logic gates and nanoseconds.
    GatesNs,
    /// Logic elements (LE) and nanoseconds, as Quartus reports them.
    LeNs,
}

impl CostUnits {
    pub const ALL: [CostUnits; 2] = [CostUnits::GatesNs, CostUnits::LeNs];
}

/// A set of costs measured by open synthesis (MT-55, MT-56, ADR 0006). The values come from
/// `docs/estudos/contadores-por-tecnologia` (`tabela.py`), each cell synthesized alone and
/// divided by the FA of the same flow. Each set fixes one architecture of the 7:3, of which
/// the 15:4 and the 31:5 are made, as measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CostProfile {
    /// sky130 hd, typical corner, ABC mapping by delay with sizing; the thermometer 7:3.
    AsicSky130,
    /// Xilinx LUT6, LUTs and LUT levels; the 7:3 described by its function.
    FpgaLut6,
    /// iCE40 LUT4, LUTs and LUT levels; the 7:3 described by its function.
    FpgaLut4,
    /// The DE2 (Cyclone II EP2C35F672C6) in Quartus II 13.0 (MT-57), in hundredths of logic
    /// elements and of nanoseconds between registers, the median of three fitter seeds;
    /// the 7:3 described by its function.
    QuartusDe2,
}

impl CostProfile {
    pub const ALL: [CostProfile; 4] = [
        CostProfile::AsicSky130,
        CostProfile::FpgaLut6,
        CostProfile::FpgaLut4,
        CostProfile::QuartusDe2,
    ];

    /// The measured costs, in hundredths, with this set as their profile.
    pub fn costs(self) -> Costs {
        // [fa, ha, c73, c154, c315], area and delay.
        let [fa, ha, c73, c154, c315] = match self {
            CostProfile::AsicSky130 => [(100, 100), (87, 52), (620, 169), (2080, 306), (4686, 478)],
            CostProfile::FpgaLut6 => [(100, 100), (100, 100), (250, 200), (750, 400), (1850, 600)],
            CostProfile::FpgaLut4 => [(100, 100), (100, 100), (400, 300), (1150, 500), (2700, 700)],
            CostProfile::QuartusDe2 => [(200, 86), (200, 86), (800, 278), (2200, 454), (5500, 570)],
        };
        Costs {
            fa_area: fa.0,
            fa_delay: fa.1,
            ha_area: ha.0,
            ha_delay: ha.1,
            c73_area: Some(c73.0),
            c73_delay: Some(c73.1),
            c154_area: Some(c154.0),
            c154_delay: Some(c154.1),
            c315_area: Some(c315.0),
            c315_delay: Some(c315.1),
            profile: Some(self),
            units: match self {
                CostProfile::QuartusDe2 => Some(CostUnits::LeNs),
                _ => None,
            },
        }
    }
}

impl Default for Costs {
    fn default() -> Costs {
        Costs {
            fa_area: 100,
            fa_delay: 100,
            ha_area: 50,
            ha_delay: 50,
            c73_area: None,
            c73_delay: None,
            c154_area: None,
            c154_delay: None,
            c315_area: None,
            c315_delay: None,
            profile: None,
            units: None,
        }
    }
}

impl Costs {
    /// Least value of a cost: 0.01. A zero delay would make an output as early as its
    /// inputs, and a zero area would make cells free.
    pub const MIN: u32 = 1;
    /// Greatest value of a cost: 100.
    pub const MAX: u32 = 10_000;
    /// Greatest value of a cost in absolute units (MT-58): 10 000, room for a 31:5 of
    /// hundreds of gates.
    pub const MAX_ABSOLUTE: u32 = 1_000_000;

    /// Every cost given within [`Costs::MIN`] and [`Costs::max`] (MT-58: [`Costs::MAX_ABSOLUTE`]
    /// in absolute units).
    pub fn is_valid(&self) -> bool {
        [self.fa_area, self.fa_delay, self.ha_area, self.ha_delay]
            .into_iter()
            .chain(
                [
                    self.c73_area,
                    self.c73_delay,
                    self.c154_area,
                    self.c154_delay,
                    self.c315_area,
                    self.c315_delay,
                ]
                .into_iter()
                .flatten(),
            )
            .all(|v| (Costs::MIN..=self.max()).contains(&v))
            && self.profile.is_none_or(|p| *self == p.costs())
    }

    /// Greatest value of a cost in the units of these costs.
    pub fn max(&self) -> u32 {
        if self.units.is_some() {
            Costs::MAX_ABSOLUTE
        } else {
            Costs::MAX
        }
    }

    /// Area of a cell. A 7:3 is 4 FA, a 15:4 is 11 FA and a 31:5 is 26 FA unless given its
    /// own (ADR 0005).
    pub fn area(&self, kind: CellKind) -> u32 {
        match kind {
            CellKind::Fa => self.fa_area,
            CellKind::Ha => self.ha_area,
            CellKind::C73 => self.c73_area.unwrap_or(4 * self.fa_area),
            CellKind::C154 => self.c154_area.unwrap_or(11 * self.fa_area),
            CellKind::C315 => self.c315_area.unwrap_or(26 * self.fa_area),
        }
    }

    /// Delay of a cell, the same for all its outputs. The internal network of a 7:3 is 3 FA
    /// deep, that of a 15:4 is 5 FA deep and that of a 31:5 is 9 FA deep (ADR 0005).
    pub fn delay(&self, kind: CellKind) -> Time {
        Time(match kind {
            CellKind::Fa => self.fa_delay,
            CellKind::Ha => self.ha_delay,
            CellKind::C73 => self.c73_delay.unwrap_or(3 * self.fa_delay),
            CellKind::C154 => self.c154_delay.unwrap_or(5 * self.fa_delay),
            CellKind::C315 => self.c315_delay.unwrap_or(9 * self.fa_delay),
        })
    }
}

/// Stable identifier of a point across the whole reduction. Input points reuse the dot id.
pub type PointId = usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// Input dot of the level-0 matrix (index into `DotMatrix::dots`).
    Input { dot: usize },
    /// Sum output of cell `cell` (its 1-based number).
    Sum { cell: usize },
    /// Carry output of cell `cell`.
    Carry { cell: usize },
    /// Output of weight `2^bit` of counter `cell`, `bit` 2 to 4 (ADR 0005).
    Upper { cell: usize, bit: u8 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub id: PointId,
    pub column: u32,
    pub ready: Time,
    pub origin: Origin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CellKind {
    Fa,
    Ha,
    /// One-column counter, 7 inputs and 3 outputs (ADR 0005).
    C73,
    /// One-column counter, 15 inputs and 4 outputs.
    C154,
    /// One-column counter, 31 inputs and 5 outputs (MT-52).
    C315,
}

impl CellKind {
    /// The kind formed by `count` points of one column, if any.
    pub fn with_inputs(count: usize) -> Option<CellKind> {
        match count {
            2 => Some(CellKind::Ha),
            3 => Some(CellKind::Fa),
            7 => Some(CellKind::C73),
            15 => Some(CellKind::C154),
            31 => Some(CellKind::C315),
            _ => None,
        }
    }

    pub fn inputs(self) -> usize {
        match self {
            CellKind::Ha => 2,
            CellKind::Fa => 3,
            CellKind::C73 => 7,
            CellKind::C154 => 15,
            CellKind::C315 => 31,
        }
    }

    /// Name of cell `n` in the diagram, the tables and the VHDL: `FA3`, `HA3`, `C73_3`,
    /// `C154_3`, `C315_3` (spec 05).
    pub fn instance(self, n: usize) -> String {
        match self {
            CellKind::Fa => format!("FA{n}"),
            CellKind::Ha => format!("HA{n}"),
            CellKind::C73 => format!("C73_{n}"),
            CellKind::C154 => format!("C154_{n}"),
            CellKind::C315 => format!("C315_{n}"),
        }
    }

    /// Output bits; bit `i` goes to column `j + i`.
    pub fn outputs(self) -> u32 {
        match self {
            CellKind::Fa | CellKind::Ha => 2,
            CellKind::C73 => 3,
            CellKind::C154 => 4,
            CellKind::C315 => 5,
        }
    }
}

/// A cell formed over the current level, not numbered yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingCell {
    pub kind: CellKind,
    pub column: u32,
    /// Inputs in canonical order (spec 02, "Ordem das entradas").
    pub inputs: Vec<PointId>,
    pub ready: Time,
}

/// A numbered cell of a concluded level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    pub number: usize,
    pub kind: CellKind,
    /// Index of the level whose points it consumed.
    pub level: usize,
    pub column: u32,
    pub inputs: Vec<PointId>,
    pub sum: PointId,
    /// `None` when the carry fell at or beyond column `W` and was dropped (CMP-09).
    pub carry: Option<PointId>,
    /// Outputs of weight 2 and 3 of a counter, those below `W` (ADR 0005); empty for FA
    /// and HA.
    pub upper: Vec<PointId>,
    pub ready: Time,
}

/// A concluded level: its points and the cells formed over them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Level {
    pub points: Vec<Point>,
    pub cells: Vec<Cell>,
    /// True for the final ripple-carry adder (CMP-11).
    pub cpa: bool,
}

/// Why "close with CPA" is not available on the current level (CMP-10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CpaBlock {
    /// A column has more than 3 points.
    ColumnTooTall { column: u32, height: u32 },
    /// A column with 3 points that is not the lowest column with 2 or more.
    ThreeNotFirst { column: u32 },
    /// No column has 2 or more points: there is nothing to add.
    NothingToAdd,
    /// Cells were formed over this level and not concluded yet.
    PendingCells,
}

/// Counts and costs of the circuit built so far (CMP-14, CMP-15, GER-04).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Metrics {
    pub fa: usize,
    pub ha: usize,
    pub c73: usize,
    pub c154: usize,
    pub c315: usize,
    pub and_gates: usize,
    /// Area of the FA and HA in hundredths of `A_FA`, under the reduction's costs.
    pub area: u32,
    /// Latest readiness among the current points and the pending cells.
    pub delay: Time,
}

impl Metrics {
    /// Area in `A_FA`.
    pub fn area_a_fa(&self) -> f64 {
        f64::from(self.area) / 100.0
    }
}

/// Cells on some path of maximum delay (CMP-15, DIA-05).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Critical {
    /// Numbers of concluded cells, ascending.
    pub cells: Vec<usize>,
    /// Indices into [`Reduction::pending`], ascending.
    pub pending: Vec<usize>,
}

/// Why an action was refused (GER-02). Carries only ids the user selected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rejection {
    /// CMP-06: "a cell adds bits of the same weight".
    MixedColumns,
    /// CMP-07: "FA takes 3 points; HA takes 2".
    WrongCount { count: usize },
    /// CMP-08: "each point goes into one cell per level".
    AlreadyInCell { point: PointId },
    /// The selected point is not in the current level.
    NotInCurrentLevel { point: PointId },
    /// The same point selected twice.
    DuplicateSelection { point: PointId },
    /// CMP-16: "a level needs at least one cell".
    EmptyLevel,
    /// CMP-10: the CPA cannot close this level yet.
    CpaUnavailable(CpaBlock),
    /// Going back to a level that is not before the current one.
    NoSuchLevel { level: usize },
}

/// Everything an action can change. The history keeps one per successful action.
#[derive(Debug, Clone, PartialEq, Eq)]
struct State {
    levels: Vec<Level>,
    points: Vec<Point>,
    pending: Vec<PendingCell>,
    /// Every point ever created, indexed by id; ids are never reused, even after going back.
    registry: Vec<Point>,
}

impl State {
    fn new_point(&mut self, column: u32, ready: Time, origin: Origin) -> Point {
        let p = Point {
            id: self.registry.len(),
            column,
            ready,
            origin,
        };
        self.registry.push(p);
        p
    }
}

/// A reduction in progress, with its undo history.
#[derive(Debug, Clone)]
pub struct Reduction {
    output_width: u32,
    and_gates: usize,
    input_signals: Vec<String>,
    costs: Costs,
    history: Vec<State>,
    cursor: usize,
}

impl Reduction {
    /// A reduction under the default costs.
    pub fn new(matrix: &DotMatrix) -> Reduction {
        Reduction::with_costs(matrix, Costs::default())
    }

    /// A reduction under `costs`, which must be valid.
    pub fn with_costs(matrix: &DotMatrix, costs: Costs) -> Reduction {
        debug_assert!(costs.is_valid());
        // Dots come in canonical generation order, which is the canonical order at t = 0.
        let points: Vec<Point> = matrix
            .dots
            .iter()
            .map(|d| Point {
                id: d.id,
                column: d.column,
                ready: Time(0),
                origin: Origin::Input { dot: d.id },
            })
            .collect();
        let input_signals = matrix
            .dots
            .iter()
            .map(|d| matrix.signals[d.signal].ident())
            .collect();
        let initial = State {
            levels: Vec::new(),
            pending: Vec::new(),
            registry: points.clone(),
            points,
        };
        Reduction {
            output_width: matrix.output_width,
            and_gates: matrix.and_gates(),
            input_signals,
            costs,
            history: vec![initial],
            cursor: 0,
        }
    }

    /// The costs readiness and area are computed with.
    pub fn costs(&self) -> Costs {
        self.costs
    }

    /// Recomputes readiness under new `costs` at every step of the history, and puts each
    /// level's points and each cell's inputs back in canonical order (GER-12). The circuit,
    /// the point ids and the cell numbers do not change, nor does the undo position.
    pub fn set_costs(&mut self, costs: Costs) {
        debug_assert!(costs.is_valid());
        self.costs = costs;
        for st in &mut self.history {
            recost(st, costs);
        }
    }

    fn state(&self) -> &State {
        &self.history[self.cursor]
    }

    /// Records a new state, dropping whatever could still be redone.
    fn commit(&mut self, state: State) {
        self.history.truncate(self.cursor + 1);
        self.history.push(state);
        self.cursor += 1;
    }

    /// Index of the current level (0 = the initial matrix).
    pub fn level(&self) -> usize {
        self.state().levels.len()
    }

    /// Points of the current level, in canonical order.
    pub fn points(&self) -> &[Point] {
        &self.state().points
    }

    /// Cells formed over the current level, in formation order.
    pub fn pending(&self) -> &[PendingCell] {
        &self.state().pending
    }

    /// Concluded levels, oldest first.
    pub fn levels(&self) -> &[Level] {
        &self.state().levels
    }

    /// Number of points per column `0..W` in the current level.
    pub fn heights(&self) -> Vec<u32> {
        let mut h = vec![0; self.output_width as usize];
        for p in self.points() {
            // Carries at or beyond W are dropped (CMP-09), so every column is below W.
            h[p.column as usize] += 1;
        }
        h
    }

    /// Identifier of the signal a point carries: `a1_b0`, `e0`, `s3`, `k3`, `k3_2`.
    pub fn signal(&self, point: &Point) -> String {
        match point.origin {
            Origin::Input { dot } => self.input_signals[dot].clone(),
            Origin::Sum { cell } => format!("s{cell}"),
            Origin::Carry { cell } => format!("k{cell}"),
            Origin::Upper { cell, bit } => format!("k{cell}_{bit}"),
        }
    }

    /// Forms an FA (3 points), an HA (2) or a 7:3, 15:4 or 31:5 counter (7, 15, 31) over the
    /// current level (CMP-01, CMP-02, CMP-18).
    pub fn form_cell(&mut self, selection: &[PointId]) -> Result<CellKind, Rejection> {
        let kind = CellKind::with_inputs(selection.len()).ok_or(Rejection::WrongCount {
            count: selection.len(),
        })?;
        for (i, id) in selection.iter().enumerate() {
            if selection[..i].contains(id) {
                return Err(Rejection::DuplicateSelection { point: *id });
            }
        }
        let st = self.state();
        let mut inputs = Vec::with_capacity(selection.len());
        for &id in selection {
            let p = st
                .points
                .iter()
                .find(|p| p.id == id)
                .ok_or(Rejection::NotInCurrentLevel { point: id })?;
            if st.pending.iter().any(|c| c.inputs.contains(&id)) {
                return Err(Rejection::AlreadyInCell { point: id });
            }
            inputs.push(*p);
        }
        let column = inputs[0].column;
        if inputs.iter().any(|p| p.column != column) {
            return Err(Rejection::MixedColumns);
        }
        inputs.sort_by(canonical);
        let ready =
            Time(inputs.iter().map(|p| p.ready.0).max().unwrap_or(0) + self.costs.delay(kind).0);

        let mut next = st.clone();
        next.pending.push(PendingCell {
            kind,
            column,
            inputs: inputs.iter().map(|p| p.id).collect(),
            ready,
        });
        self.commit(next);
        Ok(kind)
    }

    /// Numbers the pending cells and builds the next level.
    pub fn conclude_level(&mut self) -> Result<(), Rejection> {
        let st = self.state();
        if st.pending.is_empty() {
            return Err(Rejection::EmptyLevel);
        }
        let mut next = st.clone();
        let level = next.levels.len();
        let first_number = next.levels.iter().map(|l| l.cells.len()).sum::<usize>() + 1;

        // Numbering: column ascending, then formation order (stable sort keeps the latter).
        let mut order: Vec<&PendingCell> = st.pending.iter().collect();
        order.sort_by_key(|c| c.column);

        let mut cells = Vec::with_capacity(order.len());
        let mut outputs = Vec::with_capacity(2 * order.len());
        for (i, pc) in order.into_iter().enumerate() {
            let number = first_number + i;
            let sum = next.new_point(pc.column, pc.ready, Origin::Sum { cell: number });
            outputs.push(sum);
            let carry = if pc.column + 1 < self.output_width {
                let k = next.new_point(pc.column + 1, pc.ready, Origin::Carry { cell: number });
                outputs.push(k);
                Some(k.id)
            } else {
                None // always 0: the total never reaches 2^W (CMP-09)
            };
            // A counter's bits 2 and up, dropped like the carry at or beyond W (ADR 0005).
            let upper: Vec<PointId> = (2..pc.kind.outputs())
                .filter(|&bit| pc.column + bit < self.output_width)
                .map(|bit| {
                    let origin = Origin::Upper {
                        cell: number,
                        bit: bit as u8,
                    };
                    let p = next.new_point(pc.column + bit, pc.ready, origin);
                    outputs.push(p);
                    p.id
                })
                .collect();
            cells.push(Cell {
                number,
                kind: pc.kind,
                level,
                column: pc.column,
                inputs: pc.inputs.clone(),
                sum: sum.id,
                carry,
                upper,
                ready: pc.ready,
            });
        }

        let used: Vec<PointId> = st
            .pending
            .iter()
            .flat_map(|c| c.inputs.iter().copied())
            .collect();
        let mut points: Vec<Point> = st
            .points
            .iter()
            .filter(|p| !used.contains(&p.id))
            .copied()
            .collect();
        points.extend(outputs);
        points.sort_by(canonical);

        next.levels.push(Level {
            points: std::mem::replace(&mut next.points, points),
            cells,
            cpa: false,
        });
        next.pending.clear();
        self.commit(next);
        Ok(())
    }

    /// Returns to an earlier level: its cells become pending again, later ones are dropped
    /// (CMP-04).
    pub fn go_to_level(&mut self, level: usize) -> Result<(), Rejection> {
        let st = self.state();
        if level >= st.levels.len() {
            return Err(Rejection::NoSuchLevel { level });
        }
        let mut next = st.clone();
        let reopened = next.levels.swap_remove(level);
        next.levels.truncate(level);
        next.points = reopened.points;
        // The CPA's cells chain carries that are not points of the level, so they cannot be
        // edited as pending cells: going back to the CPA's level just removes it.
        let cells = if reopened.cpa {
            Vec::new()
        } else {
            reopened.cells
        };
        next.pending = cells
            .into_iter()
            .map(|c| PendingCell {
                kind: c.kind,
                column: c.column,
                inputs: c.inputs,
                ready: c.ready,
            })
            .collect();
        self.commit(next);
        Ok(())
    }

    /// Any point ever created in this reduction, including the CPA's internal carries.
    pub fn point(&self, id: PointId) -> Option<&Point> {
        self.state().registry.get(id)
    }

    /// Whether the current level can be closed with a CPA (CMP-10).
    pub fn cpa_status(&self) -> Result<(), CpaBlock> {
        if !self.pending().is_empty() {
            return Err(CpaBlock::PendingCells);
        }
        let h = self.heights();
        if let Some((column, &height)) = h.iter().enumerate().find(|&(_, &x)| x > 3) {
            return Err(CpaBlock::ColumnTooTall {
                column: column as u32,
                height,
            });
        }
        let first = h
            .iter()
            .position(|&x| x >= 2)
            .ok_or(CpaBlock::NothingToAdd)?;
        if let Some(column) = h
            .iter()
            .enumerate()
            .position(|(c, &x)| x == 3 && c != first)
        {
            return Err(CpaBlock::ThreeNotFirst {
                column: column as u32,
            });
        }
        Ok(())
    }

    /// Closes the current level with a ripple-carry adder (CMP-11).
    pub fn close_with_cpa(&mut self) -> Result<(), Rejection> {
        self.cpa_status().map_err(Rejection::CpaUnavailable)?;
        let st = self.state();
        let mut next = st.clone();
        let level = next.levels.len();
        let mut number = next.levels.iter().map(|l| l.cells.len()).sum::<usize>();
        let first = self.heights().iter().position(|&x| x >= 2).unwrap_or(0) as u32;

        let mut cells = Vec::new();
        let mut result: Vec<Point> = Vec::new();
        let mut carry: Option<Point> = None;
        for column in 0..self.output_width {
            let mut inputs: Vec<Point> = st
                .points
                .iter()
                .filter(|p| p.column == column)
                .copied()
                .collect();
            // Below the CPA every column already holds its result bit (at most one point).
            if column < first {
                result.extend(inputs);
                continue;
            }
            // The incoming carry is always the last input (spec 02, "Ordem das entradas").
            inputs.extend(carry.take());
            let kind = match inputs.len() {
                0 => continue,
                1 => {
                    result.push(inputs[0]); // a wire: the point itself is the result bit
                    continue;
                }
                2 => CellKind::Ha,
                _ => CellKind::Fa, // 3: CMP-10 guarantees no more
            };
            number += 1;
            let ready = Time(
                inputs.iter().map(|p| p.ready.0).max().unwrap_or(0) + self.costs.delay(kind).0,
            );
            let sum = next.new_point(column, ready, Origin::Sum { cell: number });
            result.push(sum);
            carry = (column + 1 < self.output_width)
                .then(|| next.new_point(column + 1, ready, Origin::Carry { cell: number }));
            cells.push(Cell {
                number,
                kind,
                level,
                column,
                inputs: inputs.iter().map(|p| p.id).collect(),
                sum: sum.id,
                carry: carry.map(|k| k.id),
                upper: Vec::new(),
                ready,
            });
        }

        result.sort_by(canonical);
        next.levels.push(Level {
            points: std::mem::replace(&mut next.points, result),
            cells,
            cpa: true,
        });
        self.commit(next);
        Ok(())
    }

    /// Every column has at most one point (CMP-12).
    pub fn is_complete(&self) -> bool {
        self.heights().iter().all(|&h| h <= 1)
    }

    /// Result bits `R_0 .. R_{W-1}` when complete: the point that carries each bit, or `None`
    /// for a constant 0 (CMP-12).
    pub fn result(&self) -> Option<Vec<Option<PointId>>> {
        self.is_complete().then(|| {
            (0..self.output_width)
                .map(|c| self.points().iter().find(|p| p.column == c).map(|p| p.id))
                .collect()
        })
    }

    /// FA, HA and AND counts and the current delay (CMP-14, CMP-15).
    pub fn metrics(&self) -> Metrics {
        let kinds = self
            .levels()
            .iter()
            .flat_map(|l| l.cells.iter().map(|c| c.kind))
            .chain(self.pending().iter().map(|c| c.kind));
        let (mut fa, mut ha, mut c73, mut c154, mut c315, mut area) = (0, 0, 0, 0, 0, 0);
        for k in kinds {
            match k {
                CellKind::Fa => fa += 1,
                CellKind::Ha => ha += 1,
                CellKind::C73 => c73 += 1,
                CellKind::C154 => c154 += 1,
                CellKind::C315 => c315 += 1,
            }
            area += self.costs.area(k);
        }
        let delay = self
            .points()
            .iter()
            .map(|p| p.ready)
            .chain(self.pending().iter().map(|c| c.ready))
            .max()
            .unwrap_or_default();
        Metrics {
            fa,
            ha,
            c73,
            c154,
            c315,
            and_gates: self.and_gates,
            area,
            delay,
        }
    }

    /// Every cell on a path of maximum delay (CMP-15).
    pub fn critical(&self) -> Critical {
        let delay = self.metrics().delay;
        let mut out = Critical::default();
        if delay == Time(0) {
            return out;
        }
        let delay_of = |k: CellKind| self.costs.delay(k).0;
        // Walk back from every point (or pending cell) that finishes at the maximum delay:
        // a cell is critical when it produces a critical point; its critical inputs are those
        // ready exactly one cell delay before it.
        let mut stack: Vec<PointId> = self
            .points()
            .iter()
            .filter(|p| p.ready == delay)
            .map(|p| p.id)
            .collect();
        for (i, pc) in self.pending().iter().enumerate() {
            if pc.ready == delay {
                out.pending.push(i);
                let want = pc.ready.0 - delay_of(pc.kind);
                stack.extend(
                    pc.inputs
                        .iter()
                        .copied()
                        .filter(|&id| self.state().registry[id].ready.0 == want),
                );
            }
        }
        let cells: Vec<&Cell> = self.levels().iter().flat_map(|l| &l.cells).collect();
        while let Some(id) = stack.pop() {
            let number = match self.state().registry[id].origin {
                Origin::Input { .. } => continue,
                Origin::Sum { cell } | Origin::Carry { cell } | Origin::Upper { cell, .. } => cell,
            };
            if out.cells.contains(&number) {
                continue;
            }
            out.cells.push(number);
            let cell = cells[number - 1];
            let want = cell.ready.0 - delay_of(cell.kind);
            stack.extend(
                cell.inputs
                    .iter()
                    .copied()
                    .filter(|&i| self.state().registry[i].ready.0 == want),
            );
        }
        out.cells.sort_unstable();
        out
    }

    /// Takes over the current circuit of `other`, built from the same matrix, as one new
    /// step of the history: undo gives this circuit back (AJU-09). False, and nothing
    /// changes, when `other` starts from another matrix or already has this circuit.
    pub fn adopt(&mut self, other: &Reduction) -> bool {
        let same_matrix = self.output_width == other.output_width
            && self.and_gates == other.and_gates
            && self.input_signals == other.input_signals
            && self.history[0] == other.history[0];
        let theirs = other.state();
        let same_circuit = self.state().levels == theirs.levels
            && self.state().points == theirs.points
            && self.state().pending == theirs.pending;
        if !same_matrix || same_circuit {
            return false;
        }
        self.commit(theirs.clone());
        true
    }

    pub fn can_undo(&self) -> bool {
        self.cursor > 0
    }

    pub fn can_redo(&self) -> bool {
        self.cursor + 1 < self.history.len()
    }

    pub fn undo(&mut self) -> bool {
        if !self.can_undo() {
            return false;
        }
        self.cursor -= 1;
        true
    }

    pub fn redo(&mut self) -> bool {
        if !self.can_redo() {
            return false;
        }
        self.cursor += 1;
        true
    }
}

/// Readiness of every point and cell of `st` under `costs`, and the canonical order again.
/// Cells are visited by number, so each cell's inputs are ready before it: they are inputs,
/// outputs of earlier levels or, in the CPA, the carry of the cell just before. Points left
/// in the registry by cells undone with "go back" belong to no cell and keep their time.
fn recost(st: &mut State, costs: Costs) {
    let mut ready: Vec<Time> = st.registry.iter().map(|p| p.ready).collect();
    for p in &st.registry {
        if let Origin::Input { .. } = p.origin {
            ready[p.id] = Time(0);
        }
    }
    let latest =
        |ready: &[Time], inputs: &[PointId]| inputs.iter().map(|&i| ready[i].0).max().unwrap_or(0);
    for level in &mut st.levels {
        for c in &mut level.cells {
            c.ready = Time(latest(&ready, &c.inputs) + costs.delay(c.kind).0);
            ready[c.sum] = c.ready;
            for k in c.carry.iter().chain(&c.upper) {
                ready[*k] = c.ready;
            }
        }
    }
    for c in &mut st.pending {
        c.ready = Time(latest(&ready, &c.inputs) + costs.delay(c.kind).0);
    }
    for p in &mut st.registry {
        p.ready = ready[p.id];
    }
    let registry = &st.registry;
    let order = |ids: &mut [PointId]| ids.sort_by(|&a, &b| canonical(&registry[a], &registry[b]));
    for level in &mut st.levels {
        for p in &mut level.points {
            p.ready = ready[p.id];
        }
        level.points.sort_by(canonical);
        let first = level.cells.first().map_or(0, |c| c.number);
        for c in &mut level.cells {
            // A CPA cell takes the carry of the cell before it last (spec 02).
            let chained = level.cpa
                && c.inputs.last().is_some_and(
                    |&i| matches!(registry[i].origin, Origin::Carry { cell } if cell >= first),
                );
            let n = c.inputs.len() - usize::from(chained);
            order(&mut c.inputs[..n]);
        }
    }
    for p in &mut st.points {
        p.ready = ready[p.id];
    }
    st.points.sort_by(canonical);
    for c in &mut st.pending {
        order(&mut c.inputs);
    }
}

/// Canonical order of points (spec 02): readiness, then inputs before outputs; inputs by
/// generation order, outputs by cell number and then by bit: sum, carry, bits 2 and up.
pub fn canonical(a: &Point, b: &Point) -> Ordering {
    fn key(p: &Point) -> (Time, u8, usize, u8) {
        match p.origin {
            Origin::Input { dot } => (p.ready, 0, dot, 0),
            Origin::Sum { cell } => (p.ready, 1, cell, 0),
            Origin::Carry { cell } => (p.ready, 1, cell, 1),
            Origin::Upper { cell, bit } => (p.ready, 1, cell, bit),
        }
    }
    key(a).cmp(&key(b))
}
