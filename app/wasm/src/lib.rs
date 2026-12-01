// Caminho relativo: app/wasm/src/lib.rs
//! Bridge between `dotree-core` and the browser. No domain rules live here (ADR 0001): this
//! crate only converts core results into JSON for the interface. Errors and warnings travel
//! as codes with parameters; the interface words them (IDI-05).

use std::collections::BTreeMap;

use dotree_core::board::{self, BoardLimit};
use dotree_core::diagram::{self, Endpoint, Layout, TableHeaders};
use dotree_core::expr::{self, Analysis, Expected, ExprError, SyntaxErrorKind, Warning};
use dotree_core::heights::{self, HeightHeaders, RowKind};
use dotree_core::help::{self, HelpLog, HelpStep, Hint, Method, NextMove};
use dotree_core::matrix::{DotMatrix, MatrixError};
use dotree_core::netlist::Netlist;
use dotree_core::optimize::{self, Mode, Preference};
use dotree_core::profile::{self, Block, InputError, Profile, ProfileError, SearchError};
use dotree_core::reduce::{
    CellKind, Costs, CpaBlock, Origin, PendingCell, Point, PointId, Reduction, Rejection,
};
use dotree_core::state::{Exercise, StateError, WidthReveal};
use dotree_core::verify::{Coverage, Progress, Verifier};
use dotree_core::vhdl::{self, Language, VhdlError};
use serde::Serialize;
use serde_json::{Value, json};
use wasm_bindgen::prelude::*;

mod netcodec;

fn search_status(found: &Result<Reduction, SearchError>) -> &'static str {
    match found {
        Ok(_) => "ok",
        Err(SearchError::TooLarge) => "tooLarge",
        Err(SearchError::NoCircuit) => "noCircuit",
    }
}

/// The optimal circuit of a height profile, searched where it is called: the page calls it
/// in a worker (MT-42). `request` comes from `Session.optimalRequest`; the answer, for
/// `Session.adoptOptimal`, carries the request back with a status and, when found, the
/// circuit in the form of an exercise file. A request that is not a profile has status
/// "noCircuit".
#[wasm_bindgen(js_name = searchOptimal)]
pub fn search_optimal(request: &str) -> String {
    let v: Value = serde_json::from_str(request).unwrap_or(Value::Null);
    let expression = v["expression"].as_str().unwrap_or_default();
    let widths: BTreeMap<char, u32> =
        serde_json::from_value(v["widths"].clone()).unwrap_or_default();
    let costs: Option<Costs> = serde_json::from_value(v["costs"].clone()).ok();
    let found = match (profile::parse(expression).ok().flatten(), costs) {
        (Some(p), Some(c)) if c.is_valid() => p.optimal_with_costs(c),
        _ => Err(SearchError::NoCircuit),
    };
    let circuit = found.as_ref().ok().map(|r| {
        serde_json::from_str::<Value>(
            &Exercise::capture(expression, &widths, r, None, HelpLog::default()).to_json(),
        )
        .expect("an exercise file is JSON")
    });
    json!({"expression": expression, "costs": v["costs"], "status": search_status(&found),
           "circuit": circuit})
    .to_string()
}

fn mode_json(mode: Mode) -> Value {
    match mode {
        Mode::Exact => json!({"mode": "exact"}),
        Mode::ExactUpTo(area) => json!({"mode": "exactUpTo", "upTo": area}),
        Mode::Heuristic => json!({"mode": "heuristic"}),
    }
}

fn mode_from(v: &Value) -> Option<Mode> {
    match v.get("mode")?.as_str()? {
        "exact" => Some(Mode::Exact),
        "exactUpTo" => Some(Mode::ExactUpTo(
            u32::try_from(v.get("upTo")?.as_u64()?).ok()?,
        )),
        "heuristic" => Some(Mode::Heuristic),
        _ => None,
    }
}

fn preference_name(p: Preference) -> &'static str {
    match p {
        Preference::FaHa => "faHa",
        Preference::UpTo73 => "upTo73",
        Preference::UpTo154 => "upTo154",
        Preference::UpTo315 => "upTo315",
    }
}

fn preference_from(name: &str) -> Option<Preference> {
    Preference::ALL
        .into_iter()
        .find(|&p| preference_name(p) == name)
}

/// The circuit of a preference in a session (AJU-15). The worker's answer is replayed
/// through the rules only when the preference is chosen, one at a time: replaying all of them
/// as the answer arrives held the page for some 70 ms on the 32 x 32 (MT-50).
enum Slot {
    /// Read from the worker's answer, not replayed yet.
    Pending(Box<Exercise>),
    /// Replayed, and whether an option of the front dominates it.
    Ready(Reduction, bool),
    /// It broke a rule, was not complete or used a compressor the preference forbids.
    Refused,
}

/// The optimizer's answer held by a session: the front, then the circuit of each
/// preference (AJU-15).
struct Found {
    mode: Mode,
    /// The options of the front.
    circuits: Vec<Reduction>,
    /// Option `circuits.len() + i` is `preferred[i]`.
    preferred: Vec<(Preference, Slot)>,
}

impl Found {
    fn from(o: optimize::Options) -> Found {
        let preferred = o
            .preferred
            .into_iter()
            .map(|p| (p.preference, Slot::Ready(p.circuit, p.dominated)))
            .collect();
        Found {
            mode: o.mode,
            circuits: o.circuits,
            preferred,
        }
    }

    /// Option `index`: of the front, or a preferred circuit already replayed.
    fn get(&self, index: usize) -> Option<&Reduction> {
        match index.checked_sub(self.circuits.len()) {
            None => self.circuits.get(index),
            Some(i) => match &self.preferred.get(i)?.1 {
                Slot::Ready(r, _) => Some(r),
                _ => None,
            },
        }
    }
}

/// The optimizer's options (AJU-14), searched where it is called: the page calls it in a
/// worker, as the optimal search (MT-42). `request` comes from `Session.optimizerRequest`;
/// the answer, for `Session.adoptOptimizer`, carries the request back with the mode and
/// each option in the form of an exercise file; `null` options for a bad request.
#[wasm_bindgen(js_name = searchOptimizer)]
pub fn search_optimizer(request: &str) -> String {
    let v: Value = serde_json::from_str(request).unwrap_or(Value::Null);
    let expression = v["expression"].as_str().unwrap_or_default();
    let widths: BTreeMap<char, u32> =
        serde_json::from_value(v["widths"].clone()).unwrap_or_default();
    let costs: Option<Costs> = serde_json::from_value(v["costs"].clone()).ok();
    let input = profile::analyze_input(expression, &widths).ok();
    let found = match (input, costs) {
        (Some(input), Some(c)) if c.is_valid() => DotMatrix::build(&input.analysis)
            .ok()
            .map(|m| optimize::optimize(&m, input.profile.as_ref(), c)),
        _ => None,
    };
    let mut out = json!({"expression": expression, "costs": v["costs"], "options": null});
    if let Some(o) = found {
        let file = |r: &Reduction| -> Value {
            serde_json::from_str(
                &Exercise::capture(expression, &widths, r, None, HelpLog::default()).to_json(),
            )
            .expect("an exercise file is JSON")
        };
        let options: Vec<Value> = o.circuits.iter().map(file).collect();
        out["options"] = options.into();
        let preferred: Vec<Value> = o
            .preferred
            .iter()
            .map(|p| json!({"preference": preference_name(p.preference), "option": file(&p.circuit)}))
            .collect();
        out["preferred"] = preferred.into();
        let mode = mode_json(o.mode);
        out.as_object_mut()
            .expect("an object")
            .extend(mode.as_object().cloned().unwrap_or_default());
    }
    out.to_string()
}

/// Core version, used by the interface to prove the WASM module loaded.
#[wasm_bindgen(js_name = coreVersion)]
pub fn core_version() -> String {
    dotree_core::version().to_owned()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TermDto {
    /// As a string: coefficients can exceed what a JS number holds exactly.
    coefficient: String,
    vars: String,
    /// Value of the term with every input at its maximum.
    max: String,
}

#[derive(Serialize)]
struct InputDto {
    var: char,
    width: u32,
    max: String,
}

#[derive(Serialize)]
struct FactorDto {
    var: char,
    bit: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DotDto {
    id: usize,
    column: u32,
    term: usize,
    signal: String,
    factors: Vec<FactorDto>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MatrixDto {
    terms: Vec<TermDto>,
    inputs: Vec<InputDto>,
    dots: Vec<DotDto>,
    heights: Vec<u32>,
    output_width: u32,
    v_max: String,
    and_gates: usize,
    warnings: Vec<Value>,
    /// Input and output heights of a height profile (EXP-16), column 0 first; null for an
    /// expression.
    profile: Option<Value>,
}

fn expected_code(e: Expected) -> &'static str {
    match e {
        Expected::Operand => "operand",
        Expected::Operator => "operator",
        Expected::CloseParen => "closeParen",
        Expected::End => "end",
    }
}

fn expr_error(e: &ExprError) -> Value {
    match e {
        ExprError::Syntax(s) => {
            let (kind, ch) = match s.kind {
                SyntaxErrorKind::Empty => ("empty", None),
                SyntaxErrorKind::UnexpectedChar(c) => ("unexpectedChar", Some(c)),
                SyntaxErrorKind::LowercaseVariable(c) => ("lowercaseVariable", Some(c)),
                SyntaxErrorKind::UnexpectedToken(c) => ("unexpectedToken", Some(c)),
                SyntaxErrorKind::UnexpectedEnd => ("unexpectedEnd", None),
                SyntaxErrorKind::ZeroCoefficient => ("zeroCoefficient", None),
                SyntaxErrorKind::NumberTooLarge => ("numberTooLarge", None),
            };
            let expected: Vec<&str> = s.expected.iter().map(|&e| expected_code(e)).collect();
            json!({"code": "syntax", "kind": kind, "char": ch, "column": s.column, "expected": expected})
        }
        ExprError::MissingWidth { var } => json!({"code": "missingWidth", "var": var}),
        ExprError::WidthOutOfRange { var, width } => json!({"code": "widthOutOfRange", "var": var,
            "width": width, "min": expr::MIN_WIDTH, "max": expr::MAX_WIDTH}),
        ExprError::RepeatedVariable { var } => json!({"code": "repeatedVariable", "var": var}),
        ExprError::NoVariables => json!({"code": "noVariables"}),
        ExprError::CoefficientTooLarge => json!({"code": "coefficientTooLarge"}),
        ExprError::TooManyInputBits { total, limit } => {
            json!({"code": "tooManyInputBits", "total": total, "limit": limit})
        }
    }
}

fn profile_error(e: &ProfileError) -> Value {
    match *e {
        ProfileError::Syntax { column } => {
            json!({"code": "profile", "kind": "syntax", "column": column})
        }
        ProfileError::NoDots => json!({"code": "profile", "kind": "noDots"}),
        ProfileError::TooManyDots { dots, limit } => {
            json!({"code": "profile", "kind": "tooManyDots", "dots": dots, "limit": limit})
        }
        ProfileError::TooManyColumns { limit } => {
            json!({"code": "profile", "kind": "tooManyColumns", "limit": limit})
        }
        ProfileError::OutputTooSmall { column } => {
            json!({"code": "profile", "kind": "outputTooSmall", "column": column})
        }
        ProfileError::EmptyColumn { column } => {
            json!({"code": "profile", "kind": "emptyColumn", "column": column})
        }
    }
}

fn block_json(b: Block) -> Value {
    match b {
        Block::FullAdder => json!({"code": "fullAdder"}),
        Block::HalfAdder => json!({"code": "halfAdder"}),
        Block::Adder { bits } => json!({"code": "adder", "bits": bits}),
        Block::AdderWithCarryIn { bits } => json!({"code": "adderWithCarryIn", "bits": bits}),
        Block::CarrySave { bits } => json!({"code": "carrySave", "bits": bits}),
        Block::Counter => json!({"code": "counter"}),
        Block::Compressor => json!({"code": "compressor"}),
    }
}

fn failure(error: Value) -> String {
    json!({"ok": false, "error": error}).to_string()
}

/// Parses the widths, analyses the expression and builds the level-0 matrix, or returns the
/// error object shared by `buildMatrix` and `Session.open`.
fn parse_widths(widths_json: &str) -> Result<BTreeMap<char, u32>, Value> {
    let Ok(raw) = serde_json::from_str::<BTreeMap<String, u32>>(widths_json) else {
        return Err(json!({"code": "badWidths"}));
    };
    let mut widths = BTreeMap::new();
    for (k, w) in raw {
        let mut chars = k.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) => {
                widths.insert(c, w);
            }
            _ => return Err(json!({"code": "badWidths"})),
        }
    }
    Ok(widths)
}

/// The analysed input (an expression, or a height profile, EXP-16) and its matrix.
type Built = (Analysis, DotMatrix, Option<Profile>);

fn analyze_and_build(src: &str, widths_json: &str) -> Result<Built, Value> {
    let widths = parse_widths(widths_json)?;
    let input = profile::analyze_input(src, &widths).map_err(|e| match e {
        InputError::Expr(e) => expr_error(&e),
        InputError::Profile(e) => profile_error(&e),
    })?;
    let analysis = input.analysis;
    let m = DotMatrix::build(&analysis).map_err(|e| match e {
        MatrixError::TooManyDots { count, limit } => {
            json!({"code": "tooManyDots", "count": count, "limit": limit})
        }
    })?;
    Ok((analysis, m, input.profile))
}

/// Builds the level-0 matrix of `src` with the widths in `widths_json` (an object such as
/// `{"A": 3, "B": 2}`). Returns `{"ok": true, "matrix": …}` or `{"ok": false, "error": …}`.
#[wasm_bindgen(js_name = buildMatrix)]
pub fn build_matrix(src: &str, widths_json: &str) -> String {
    let (analysis, m, profile) = match analyze_and_build(src, widths_json) {
        Ok(built) => built,
        Err(e) => return failure(e),
    };
    let dto = MatrixDto {
        terms: m
            .terms
            .iter()
            .enumerate()
            .map(|(i, t)| TermDto {
                coefficient: t.coefficient.to_string(),
                vars: t.vars.iter().collect(),
                max: m.term_max(i).to_string(),
            })
            .collect(),
        inputs: m
            .widths
            .iter()
            .map(|(&var, &width)| InputDto {
                var,
                width,
                max: m.input_max(var).to_string(),
            })
            .collect(),
        dots: m
            .dots
            .iter()
            .map(|d| {
                let s = &m.signals[d.signal];
                DotDto {
                    id: d.id,
                    column: d.column,
                    term: d.term,
                    signal: s.ident(),
                    factors: s
                        .factors
                        .iter()
                        .map(|f| FactorDto {
                            var: f.var,
                            bit: f.bit,
                        })
                        .collect(),
                }
            })
            .collect(),
        heights: m.heights(),
        output_width: m.output_width,
        v_max: m.v_max.to_string(),
        and_gates: m.and_gates(),
        warnings: analysis
            .warnings
            .iter()
            .map(|w| match w {
                Warning::UnusedWidth { var } => json!({"code": "unusedWidth", "var": var}),
            })
            .collect(),
        profile: profile.map(|p| json!({"input": p.input, "output": p.output})),
    };
    json!({"ok": true, "matrix": dto}).to_string()
}

// ------------------------------------------------------------------ compression (MT-12a)

fn kind_code(k: CellKind) -> &'static str {
    match k {
        CellKind::Fa => "fa",
        CellKind::Ha => "ha",
        CellKind::C73 => "c73",
        CellKind::C154 => "c154",
        CellKind::C315 => "c315",
    }
}

fn cpa_block(b: &CpaBlock) -> Value {
    match b {
        CpaBlock::ColumnTooTall { column, height } => {
            json!({"code": "columnTooTall", "column": column, "height": height})
        }
        CpaBlock::ThreeNotFirst { column } => json!({"code": "threeNotFirst", "column": column}),
        CpaBlock::NothingToAdd => json!({"code": "nothingToAdd"}),
        CpaBlock::PendingCells => json!({"code": "pendingCells"}),
    }
}

/// Refusals travel as rule codes, carrying only ids the user selected (GER-02).
fn rejection(r: &Rejection) -> Value {
    match r {
        Rejection::MixedColumns => json!({"code": "mixedColumns"}),
        Rejection::WrongCount { count } => json!({"code": "wrongCount", "count": count}),
        Rejection::AlreadyInCell { point } => json!({"code": "alreadyInCell", "point": point}),
        Rejection::NotInCurrentLevel { point } => {
            json!({"code": "notInCurrentLevel", "point": point})
        }
        Rejection::DuplicateSelection { point } => {
            json!({"code": "duplicateSelection", "point": point})
        }
        Rejection::EmptyLevel => json!({"code": "emptyLevel"}),
        Rejection::CpaUnavailable(b) => json!({"code": "cpaUnavailable", "block": cpa_block(b)}),
        Rejection::NoSuchLevel { level } => json!({"code": "noSuchLevel", "level": level}),
    }
}

fn outcome(r: Result<Value, Rejection>) -> String {
    match r {
        Ok(Value::Null) => json!({"ok": true}),
        Ok(v) => {
            let mut o = json!({"ok": true});
            o.as_object_mut()
                .unwrap()
                .extend(v.as_object().cloned().unwrap_or_default());
            o
        }
        Err(e) => json!({"ok": false, "rejection": rejection(&e)}),
    }
    .to_string()
}

/// The method of an automatic solution (AJU-05, AJU-10, AJU-13).
#[wasm_bindgen]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolutionMethod {
    Dadda,
    Wallace,
    /// The optimal circuit of a height profile (AJU-12).
    Optimal,
    /// Dadda's targets with an FA wherever 3 points are free (AJU-13). Last, so the numbers
    /// of the others do not change.
    Parhami,
}

impl SolutionMethod {
    /// The three counted steps of this method: result, path, applied.
    fn steps(self) -> [HelpStep; 3] {
        match self {
            SolutionMethod::Dadda => [
                HelpStep::Solution,
                HelpStep::SolutionPath,
                HelpStep::SolutionApplied,
            ],
            SolutionMethod::Wallace => [
                HelpStep::Wallace,
                HelpStep::WallacePath,
                HelpStep::WallaceApplied,
            ],
            SolutionMethod::Optimal => [
                HelpStep::Optimal,
                HelpStep::OptimalPath,
                HelpStep::OptimalApplied,
            ],
            SolutionMethod::Parhami => [
                HelpStep::Parhami,
                HelpStep::ParhamiPath,
                HelpStep::ParhamiApplied,
            ],
        }
    }

    /// How many times result, path and applied were counted for this method.
    fn counts(self, l: &HelpLog) -> [u32; 3] {
        match self {
            SolutionMethod::Dadda => [l.solution, l.solution_path, l.solution_applied],
            SolutionMethod::Wallace => [l.wallace, l.wallace_path, l.wallace_applied],
            SolutionMethod::Optimal => [l.optimal, l.optimal_path, l.optimal_applied],
            SolutionMethod::Parhami => [l.parhami, l.parhami_path, l.parhami_applied],
        }
    }
}

/// A compression in progress (MT-12a). Every action returns JSON; `snapshot` returns the
/// whole state the interface draws. Times and areas are in hundredths of `T_FA` and `A_FA`,
/// under the session's costs (GER-12).
#[wasm_bindgen]
pub struct Session {
    reduction: Reduction,
    /// Term of each input dot, for its colour (COR-01).
    dot_terms: Vec<usize>,
    /// The level-0 matrix: the automatic solution and the lower bound start from it.
    matrix: DotMatrix,
    /// Helps revealed so far (AJU-07); outside the undo history.
    log: HelpLog,
    /// What the exercise was opened with, for the exercise file (SAL-02).
    expression: String,
    widths: BTreeMap<char, u32>,
    /// The width challenge, once answered or given up (EXP-10); outside the undo history.
    width: Option<WidthReveal>,
    /// The height profile the exercise was opened with (EXP-16), if any.
    profile: Option<Profile>,
    /// Its optimal circuit under the current costs (AJU-12): `None` until a search ends.
    /// The page runs the search in a worker and hands the result over (MT-42).
    optimal: Option<Result<Reduction, SearchError>>,
    /// The optimizer's options under the current costs (AJU-14): `None` until a search
    /// ends, in a worker or here.
    optimizer: Option<Found>,
}

impl Session {
    fn with(
        reduction: Reduction,
        matrix: DotMatrix,
        expression: &str,
        widths: &BTreeMap<char, u32>,
        profile: Option<Profile>,
    ) -> Session {
        Session {
            reduction,
            dot_terms: matrix.dots.iter().map(|d| d.term).collect(),
            matrix,
            log: HelpLog::default(),
            expression: expression.into(),
            widths: widths.clone(),
            width: None,
            profile,
            optimal: None,
            optimizer: None,
        }
    }

    /// The optimal circuit of the profile once a search ended; `None` without a profile or
    /// while the search runs.
    fn optimal(&self) -> Option<&Result<Reduction, SearchError>> {
        self.profile.as_ref()?;
        self.optimal.as_ref()
    }

    /// The circuit of `method` from level 0; `None` for the optimum when there is no
    /// profile or the search found nothing.
    fn solution_reduction(&self, method: SolutionMethod) -> Option<Reduction> {
        let costs = self.reduction.costs();
        let solve = |m: Method| Some(help::solution_with_costs(&self.matrix, m, costs));
        match method {
            SolutionMethod::Dadda => solve(Method::Dadda),
            SolutionMethod::Wallace => solve(Method::Wallace),
            SolutionMethod::Parhami => solve(Method::DaddaParhami),
            SolutionMethod::Optimal => self.optimal()?.as_ref().ok().cloned(),
        }
    }

    fn bound_json(&self) -> String {
        let b = help::lower_bound(&self.matrix);
        json!({"dots": b.dots, "outputWidth": b.output_width, "value": b.value}).to_string()
    }

    /// The solution of `method` as a session of its own. Without an optimum (no profile, or
    /// a search that found nothing), the optimum's session is the empty circuit; the
    /// interface asks for it only after `optimalSearch` said "ok".
    fn solution_session(&self, method: SolutionMethod) -> Session {
        Session::with(
            self.solution_reduction(method)
                .unwrap_or_else(|| Reduction::with_costs(&self.matrix, self.reduction.costs())),
            self.matrix.clone(),
            &self.expression,
            &self.widths,
            self.profile.clone(),
        )
    }

    fn point(&self, p: &Point) -> Value {
        let (origin, term) = match p.origin {
            Origin::Input { dot } => ("input", Some(self.dot_terms[dot])),
            Origin::Sum { .. } => ("sum", None),
            Origin::Carry { .. } => ("carry", None),
            Origin::Upper { .. } => ("upper", None),
        };
        json!({"id": p.id, "column": p.column, "ready": p.ready.0,
               "signal": self.reduction.signal(p), "origin": origin, "term": term})
    }

    fn points(&self, ps: &[Point]) -> Vec<Value> {
        ps.iter().map(|p| self.point(p)).collect()
    }
}

fn costs_json(c: Costs) -> Value {
    serde_json::to_value(c).expect("plain data always serializes")
}

fn state_error(e: &StateError) -> Value {
    match e {
        StateError::Malformed(detail) => json!({"code": "malformed", "detail": detail}),
        StateError::NotAnExercise => json!({"code": "notExercise"}),
        StateError::OldSchema { found } => json!({"code": "oldSchema", "found": found}),
        StateError::FutureSchema { found } => json!({"code": "futureSchema", "found": found}),
        StateError::BadExpression => json!({"code": "badExpression"}),
        StateError::InconsistentCell { level, position } => {
            json!({"code": "inconsistentCell", "level": level, "position": position})
        }
        StateError::InconsistentLevel { level } => {
            json!({"code": "inconsistentLevel", "level": level})
        }
        StateError::InconsistentReveals => json!({"code": "inconsistentReveals"}),
    }
}

fn pending(c: &PendingCell) -> Value {
    json!({"kind": kind_code(c.kind), "column": c.column, "inputs": c.inputs, "ready": c.ready.0})
}

#[wasm_bindgen]
impl Session {
    /// Opens a session on the level-0 matrix, or returns the error JSON of `buildMatrix`.
    pub fn open(src: &str, widths_json: &str) -> Result<Session, String> {
        let (_, m, profile) = analyze_and_build(src, widths_json).map_err(|e| e.to_string())?;
        // A profile ignores the widths (EXP-16), so its file keeps none.
        let widths = if profile.is_some() {
            BTreeMap::new()
        } else {
            parse_widths(widths_json).expect("checked by analyze_and_build")
        };
        Ok(Session::with(Reduction::new(&m), m, src, &widths, profile))
    }

    // ------------------------------------------------------------ exercise file (spec 08)

    /// The exercise as a JSON file (SAL-02).
    pub fn exercise(&self) -> String {
        Exercise::capture(
            &self.expression,
            &self.widths,
            &self.reduction,
            self.width,
            self.log,
        )
        .to_json()
    }

    /// Opens an exercise file, or returns why not as JSON `{"code": …}` (SAL-03).
    pub fn restore(file: &str) -> Result<Session, String> {
        let open = || {
            let ex = Exercise::parse(file)?;
            let (m, r) = ex.restore()?;
            let mut s = Session::with(r, m, &ex.expression, &ex.widths, ex.profile());
            s.log = ex.help;
            s.width = ex.reveals.width;
            Ok(s)
        };
        open().map_err(|e: StateError| state_error(&e).to_string())
    }

    // ------------------------------------------------------------ costs (GER-12, MT-45)

    /// Area and delay of the cells, in hundredths: `{faArea, faDelay, haArea, haDelay}` and,
    /// when given, `c73Area`, `c73Delay`, `c154Area`, `c154Delay`, `c315Area` and `c315Delay`
    /// (ADR 0005).
    pub fn costs(&self) -> String {
        costs_json(self.reduction.costs()).to_string()
    }

    /// Sets new costs (the same JSON as `costs`) and recomputes readiness, metrics and the
    /// solutions under them. False, with nothing changed, for anything else than whole
    /// numbers from 1 to 10 000. Not a step of the undo history, and not a help.
    #[wasm_bindgen(js_name = setCosts)]
    pub fn set_costs(&mut self, costs_json: &str) -> bool {
        let Ok(costs) = serde_json::from_str::<Costs>(costs_json) else {
            return false;
        };
        if !costs.is_valid() {
            return false;
        }
        if costs != self.reduction.costs() {
            self.reduction.set_costs(costs);
            self.optimal = None;
            self.optimizer = None;
        }
        true
    }

    pub fn expression(&self) -> String {
        self.expression.clone()
    }

    /// The widths the exercise was opened with, as a JSON object.
    pub fn widths(&self) -> String {
        let w: BTreeMap<String, u32> = self
            .widths
            .iter()
            .map(|(k, v)| (k.to_string(), *v))
            .collect();
        json!(w).to_string()
    }

    /// The width challenge was answered (`Some`) or given up (`None`); only the first
    /// call counts, as the challenge closes after it (EXP-10).
    #[wasm_bindgen(js_name = revealWidth)]
    pub fn reveal_width(&mut self, answer: Option<u32>) {
        self.width.get_or_insert(WidthReveal {
            answer,
            path: false,
        });
    }

    /// Step 2 of the width (GER-03); false while step 1 has not happened.
    #[wasm_bindgen(js_name = revealWidthPath)]
    pub fn reveal_width_path(&mut self) -> bool {
        self.width.as_mut().map(|w| w.path = true).is_some()
    }

    /// What was revealed so far, so a reopened exercise shows it again without asking.
    pub fn revealed(&self) -> String {
        let stage = |result: u32, path: u32| match (result, path) {
            (0, _) => "none",
            (_, 0) => "result",
            _ => "path",
        };
        let l = &self.log;
        json!({"width": self.width,
               "lowerBound": stage(l.lower_bound, l.lower_bound_path),
               "solution": stage(l.solution, l.solution_path),
               "wallace": stage(l.wallace, l.wallace_path),
               "parhami": stage(l.parhami, l.parhami_path),
               "optimal": stage(l.optimal, l.optimal_path),
               "optimizer": stage(l.optimizer, l.optimizer_path),
               "block": l.block > 0})
        .to_string()
    }

    pub fn snapshot(&self) -> String {
        let r = &self.reduction;
        let levels: Vec<Value> = r
            .levels()
            .iter()
            .map(|l| {
                let cells: Vec<Value> = l
                    .cells
                    .iter()
                    .map(|c| {
                        json!({"number": c.number, "kind": kind_code(c.kind), "column": c.column,
                               "inputs": c.inputs, "sum": c.sum, "carry": c.carry,
                               "upper": c.upper, "ready": c.ready.0})
                    })
                    .collect();
                json!({"points": self.points(&l.points), "cells": cells, "cpa": l.cpa})
            })
            .collect();
        let m = r.metrics();
        let critical = r.critical();
        json!({
            "level": r.level(),
            "levels": levels,
            "current": {
                "points": self.points(r.points()),
                "pending": r.pending().iter().map(pending).collect::<Vec<_>>(),
            },
            "heights": r.heights(),
            "metrics": {"fa": m.fa, "ha": m.ha, "c73": m.c73, "c154": m.c154, "c315": m.c315,
                        "andGates": m.and_gates,
                        "area": m.area, "delay": m.delay.0},
            "costs": costs_json(r.costs()),
            "canUndo": r.can_undo(),
            "canRedo": r.can_redo(),
            // Why "close with CPA" is disabled, or null when it is available (CMP-10).
            "cpa": r.cpa_status().err().as_ref().map(cpa_block),
            // Result bits R_0..R_{W-1} once complete; null marks a constant 0 (CMP-12).
            "result": r.result(),
            // Shown only on request (CMP-15); pending cells by index into current.pending.
            "critical": {"cells": critical.cells, "pending": critical.pending},
            // The output profile, column 0 first, and whether it was reached (CMP-19).
            "profile": self.profile.as_ref().map(|p| json!({
                "output": p.output, "reached": p.reached(r)})),
        })
        .to_string()
    }

    /// Forms an FA or HA from the selected point ids (a JSON array).
    #[wasm_bindgen(js_name = formCell)]
    pub fn form_cell(&mut self, selection_json: &str) -> String {
        let Ok(selection) = serde_json::from_str::<Vec<PointId>>(selection_json) else {
            return json!({"ok": false, "rejection": {"code": "badSelection"}}).to_string();
        };
        outcome(
            self.reduction
                .form_cell(&selection)
                .map(|k| json!({"kind": kind_code(k)})),
        )
    }

    #[wasm_bindgen(js_name = concludeLevel)]
    pub fn conclude_level(&mut self) -> String {
        outcome(self.reduction.conclude_level().map(|()| Value::Null))
    }

    /// Closes the current level with a ripple-carry adder (CMP-11).
    #[wasm_bindgen(js_name = closeWithCpa)]
    pub fn close_with_cpa(&mut self) -> String {
        outcome(self.reduction.close_with_cpa().map(|()| Value::Null))
    }

    /// Goes back to concluded level `level` (CMP-04).
    #[wasm_bindgen(js_name = goToLevel)]
    pub fn go_to_level(&mut self, level: usize) -> String {
        outcome(self.reduction.go_to_level(level).map(|()| Value::Null))
    }

    // ------------------------------------------------------------ help (spec 03, MT-13)
    // Each call is a reveal: the interface calls only after the user confirmed (AJU-02).

    /// The next hint that applies now, cycling through them on each request; `null` when
    /// none applies (complete circuit), which is not counted.
    pub fn hint(&mut self) -> String {
        let list = help::hints(&self.reduction);
        if list.is_empty() {
            return json!({"hint": null}).to_string();
        }
        let shown = list[self.log.hints as usize % list.len()];
        self.log.record(HelpStep::Hint);
        let hint = match shown {
            Hint::MinLevelsLeft { height, levels } => {
                json!({"code": "minLevelsLeft", "height": height, "levels": levels})
            }
            Hint::TallestColumn { column, height } => {
                json!({"code": "tallestColumn", "column": column, "height": height})
            }
            Hint::IdlePoints => json!({"code": "idlePoints"}),
            Hint::CpaReady => json!({"code": "cpaReady"}),
        };
        json!({ "hint": hint }).to_string()
    }

    /// What Dadda's method would do now (AJU-04). Forms nothing.
    #[wasm_bindgen(js_name = nextMove)]
    pub fn next_move(&mut self) -> String {
        let out = match help::next_move(&self.reduction) {
            NextMove::FormCell { kind, points } => {
                json!({"move": "formCell", "kind": kind_code(kind), "points": points})
            }
            NextMove::ConcludeLevel => json!({"move": "concludeLevel"}),
            NextMove::CloseWithCpa => json!({"move": "closeWithCpa"}),
            NextMove::Complete => return json!({"move": "complete"}).to_string(),
        };
        self.log.record(HelpStep::NextMove);
        out.to_string()
    }

    /// The lower bound and the numbers behind it (AJU-06); `path` counts step 2.
    #[wasm_bindgen(js_name = lowerBound)]
    pub fn lower_bound(&mut self, path: bool) -> String {
        self.log.record(if path {
            HelpStep::LowerBoundPath
        } else {
            HelpStep::LowerBound
        });
        self.bound_json()
    }

    /// The lower bound again, uncounted, once it was revealed; `None` before that (GER-01).
    #[wasm_bindgen(js_name = shownLowerBound)]
    pub fn shown_lower_bound(&self) -> Option<String> {
        (self.log.lower_bound > 0).then(|| self.bound_json())
    }

    /// The solution of `method` from level 0 as a separate session (AJU-03, AJU-05,
    /// AJU-10); `path` counts step 2. The student's circuit is untouched.
    pub fn solution(&mut self, path: bool, method: SolutionMethod) -> Session {
        let [result, step2, _] = method.steps();
        self.log.record(if path { step2 } else { result });
        self.solution_session(method)
    }

    /// The solution again, uncounted, once it was revealed; `None` before that (GER-01).
    #[wasm_bindgen(js_name = shownSolution)]
    pub fn shown_solution(&self, method: SolutionMethod) -> Option<Session> {
        // While the optimum is searched again, there is nothing to show in its place.
        if method == SolutionMethod::Optimal && self.solution_reduction(method).is_none() {
            return None;
        }
        (method.counts(&self.log)[0] > 0).then(|| self.solution_session(method))
    }

    /// Replaces the student's circuit with the solution of `method` as one undo step
    /// (AJU-09, AJU-10). False, with nothing changed or counted, before step 2 of that
    /// method's solution was revealed or when the circuit already is the solution.
    #[wasm_bindgen(js_name = applySolution)]
    pub fn apply_solution(&mut self, method: SolutionMethod) -> bool {
        if method.counts(&self.log)[1] == 0 {
            return false;
        }
        let Some(solution) = self.solution_reduction(method) else {
            return false;
        };
        let applied = self.reduction.adopt(&solution);
        if applied {
            self.log.record(method.steps()[2]);
        }
        applied
    }

    /// Whether the optimal circuit of the profile can be shown: "ok", "tooLarge",
    /// "noCircuit", or "pending" while no search has ended under the current costs; `None`
    /// without a profile. Reveals and counts nothing, and searches nothing (AJU-12, MT-42).
    #[wasm_bindgen(js_name = optimalSearch)]
    pub fn optimal_search(&self) -> Option<String> {
        self.profile.as_ref()?;
        Some(
            self.optimal
                .as_ref()
                .map_or("pending", search_status)
                .into(),
        )
    }

    /// What a worker needs to search the optimum (`searchOptimal`): the profile and the
    /// costs in force, as JSON; `None` without a profile (MT-42).
    #[wasm_bindgen(js_name = optimalRequest)]
    pub fn optimal_request(&self) -> Option<String> {
        self.profile.as_ref()?;
        Some(
            json!({"expression": self.expression, "widths": self.widths,
                   "costs": self.reduction.costs()})
            .to_string(),
        )
    }

    /// Takes the result of `searchOptimal` and returns its status, or `None`, keeping
    /// nothing, when it was searched for other costs or another profile, or its circuit
    /// breaks a rule or misses the profile: the circuit is replayed through the rules, as a
    /// saved exercise is (SAL-03). Reveals and counts nothing (MT-42).
    #[wasm_bindgen(js_name = adoptOptimal)]
    pub fn adopt_optimal(&mut self, result_json: &str) -> Option<String> {
        let profile = self.profile.as_ref()?;
        let v: Value = serde_json::from_str(result_json).ok()?;
        let costs: Costs = serde_json::from_value(v.get("costs")?.clone()).ok()?;
        if v.get("expression")?.as_str()? != self.expression || costs != self.reduction.costs() {
            return None;
        }
        let found = match v.get("status")?.as_str()? {
            "tooLarge" => Err(SearchError::TooLarge),
            "noCircuit" => Err(SearchError::NoCircuit),
            "ok" => {
                let file = Exercise::parse(&v.get("circuit")?.to_string()).ok()?;
                if file.expression != self.expression || file.costs != costs {
                    return None;
                }
                let (_, r) = file.restore().ok()?;
                if !profile.reached(&r) {
                    return None;
                }
                Ok(r)
            }
            _ => return None,
        };
        let status = search_status(&found);
        self.optimal = Some(found);
        Some(status.into())
    }

    /// Searches the optimum here, on the calling thread: the fallback when the worker is
    /// gone (MT-42). Same answer as `optimalSearch` afterwards.
    #[wasm_bindgen(js_name = searchOptimal)]
    pub fn search_optimal(&mut self) -> Option<String> {
        let p = self.profile.as_ref()?;
        if self.optimal.is_none() {
            self.optimal = Some(p.optimal_with_costs(self.reduction.costs()));
        }
        self.optimal_search()
    }

    // ------------------------------------------------------------ optimizer (AJU-14, MT-46)

    /// "pending" while no search of the optimizer has ended under the current costs, then
    /// "ok". Reveals and counts nothing, and searches nothing.
    #[wasm_bindgen(js_name = optimizerSearch)]
    pub fn optimizer_search(&self) -> String {
        if self.optimizer.is_some() {
            "ok"
        } else {
            "pending"
        }
        .into()
    }

    /// What a worker needs to run the optimizer (`searchOptimizer`): the expression or
    /// profile, the widths and the costs in force, as JSON.
    #[wasm_bindgen(js_name = optimizerRequest)]
    pub fn optimizer_request(&self) -> String {
        json!({"expression": self.expression, "widths": self.widths,
               "costs": self.reduction.costs()})
        .to_string()
    }

    /// Takes the result of `searchOptimizer` and returns "ok", or `None`, keeping nothing,
    /// when it was searched for other costs or another exercise, or one of its options
    /// breaks a rule or is not complete (at the profile, for a profile): each option is
    /// replayed through the rules, as a saved exercise is (SAL-03). Reveals and counts
    /// nothing.
    #[wasm_bindgen(js_name = adoptOptimizer)]
    pub fn adopt_optimizer(&mut self, result_json: &str) -> Option<String> {
        let v: Value = serde_json::from_str(result_json).ok()?;
        let costs: Costs = serde_json::from_value(v.get("costs")?.clone()).ok()?;
        if v.get("expression")?.as_str()? != self.expression || costs != self.reduction.costs() {
            return None;
        }
        let mode = mode_from(&v)?;
        let options = v.get("options")?.as_array()?;
        if options.is_empty() {
            return None;
        }
        let mut circuits = Vec::new();
        for option in options {
            circuits.push(self.restored(self.file_of(option, costs)?)?);
        }
        let mut preferred = Vec::new();
        for p in v
            .get("preferred")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let preference = preference_from(p.get("preference")?.as_str()?)?;
            let file = self.file_of(p.get("option")?, costs)?;
            preferred.push((preference, Slot::Pending(Box::new(file))));
        }
        self.optimizer = Some(Found {
            mode,
            circuits,
            preferred,
        });
        Some("ok".into())
    }

    /// One option of a search's answer as an exercise file; `None` when it is for another
    /// exercise or other costs.
    fn file_of(&self, option: &Value, costs: Costs) -> Option<Exercise> {
        let file = Exercise::parse(&option.to_string()).ok()?;
        (file.expression == self.expression && file.widths == self.widths && file.costs == costs)
            .then_some(file)
    }

    /// An option replayed through the rules; `None` when it breaks a rule or is not
    /// complete (at the profile).
    fn restored(&self, file: Exercise) -> Option<Reduction> {
        let (_, r) = file.restore().ok()?;
        let done = match &self.profile {
            Some(p) => p.reached(&r),
            None => r.is_complete(),
        };
        done.then_some(r)
    }

    /// Runs the optimizer here, on the calling thread: the fallback when the worker is gone.
    /// Same answer as `optimizerSearch` afterwards.
    #[wasm_bindgen(js_name = searchOptimizer)]
    pub fn search_optimizer_here(&mut self) -> String {
        if self.optimizer.is_none() {
            let o = optimize::optimize(&self.matrix, self.profile.as_ref(), self.reduction.costs());
            self.optimizer = Some(Found::from(o));
        }
        self.optimizer_search()
    }

    fn optimizer_json(&self) -> Option<String> {
        let found = self.optimizer.as_ref()?;
        let mut v = mode_json(found.mode);
        v["count"] = found.circuits.len().into();
        let preferred: Vec<&str> = found
            .preferred
            .iter()
            .filter(|(_, slot)| !matches!(slot, Slot::Refused))
            .map(|&(p, _)| preference_name(p))
            .collect();
        v["preferred"] = preferred.into();
        Some(v.to_string())
    }

    /// The optimizer's options as a counted reveal: step 1 (their metrics, in the
    /// comparison) or, with `path`, step 2 (their levels). `{mode, upTo?, count}`; `None`,
    /// uncounted, while the search runs, and for step 2 before step 1.
    pub fn optimizer(&mut self, path: bool) -> Option<String> {
        let out = self.optimizer_json()?;
        if path && self.log.optimizer == 0 {
            return None;
        }
        self.log.record(if path {
            HelpStep::OptimizerPath
        } else {
            HelpStep::Optimizer
        });
        Some(out)
    }

    /// The options again, uncounted, once step 1 was revealed; `None` before that or while
    /// a search runs again (GER-01).
    #[wasm_bindgen(js_name = shownOptimizer)]
    pub fn shown_optimizer(&self) -> Option<String> {
        (self.log.optimizer > 0).then(|| self.optimizer_json())?
    }

    /// The circuit of preference `name` (AJU-15), once step 1 was revealed: `{index,
    /// dominated}`, its index among the options and whether an option of the front
    /// dominates it. Replayed through the rules on the first call; `None`, then and after,
    /// when it breaks a rule, is not complete or uses a compressor the preference forbids,
    /// and for a preference without a circuit. Uncounted.
    #[wasm_bindgen(js_name = optimizerPreferred)]
    pub fn optimizer_preferred(&mut self, name: &str) -> Option<String> {
        if self.log.optimizer == 0 {
            return None;
        }
        let preference = preference_from(name)?;
        let found = self.optimizer.as_ref()?;
        let i = found.preferred.iter().position(|(p, _)| *p == preference)?;
        if let Slot::Pending(file) = &found.preferred[i].1 {
            let replayed = self.restored(*file.clone()).filter(|r| {
                r.levels()
                    .iter()
                    .flat_map(|l| &l.cells)
                    .all(|c| preference.allows(c.kind))
            });
            let found = self.optimizer.as_mut()?;
            found.preferred[i].1 = match replayed {
                Some(r) => {
                    let dominated = found.circuits.iter().any(|f| optimize::dominates(f, &r));
                    Slot::Ready(r, dominated)
                }
                None => Slot::Refused,
            };
        }
        let found = self.optimizer.as_ref()?;
        match &found.preferred[i].1 {
            Slot::Ready(_, dominated) => {
                Some(json!({"index": found.circuits.len() + i, "dominated": dominated}).to_string())
            }
            _ => None,
        }
    }

    /// Option `index` as a session of its own, uncounted, once step 1 was revealed; `None`
    /// otherwise.
    #[wasm_bindgen(js_name = optimizerOption)]
    pub fn optimizer_option(&self, index: usize) -> Option<Session> {
        if self.log.optimizer == 0 {
            return None;
        }
        let r = self.optimizer.as_ref()?.get(index)?;
        Some(Session::with(
            r.clone(),
            self.matrix.clone(),
            &self.expression,
            &self.widths,
            self.profile.clone(),
        ))
    }

    /// Replaces the student's circuit with option `index` as one undo step (AJU-09). False,
    /// with nothing changed or counted, before step 2, for no such option, or when the
    /// circuit already is that option.
    #[wasm_bindgen(js_name = applyOptimizerOption)]
    pub fn apply_optimizer_option(&mut self, index: usize) -> bool {
        if self.log.optimizer_path == 0 {
            return false;
        }
        let Some(r) = self.optimizer.as_ref().and_then(|o| o.get(index)) else {
            return false;
        };
        let applied = self.reduction.adopt(&r.clone());
        if applied {
            self.log.record(HelpStep::OptimizerApplied);
        }
        applied
    }

    /// The known block the profile describes, as a counted reveal (AJU-12); `null` without
    /// a profile, uncounted.
    pub fn block(&mut self) -> String {
        let Some(p) = &self.profile else {
            return Value::Null.to_string();
        };
        let block = block_json(p.block());
        self.log.record(HelpStep::Block);
        block.to_string()
    }

    /// The block again, uncounted, once it was revealed; `None` before that (GER-01).
    #[wasm_bindgen(js_name = shownBlock)]
    pub fn shown_block(&self) -> Option<String> {
        let p = self.profile.as_ref()?;
        (self.log.block > 0).then(|| block_json(p.block()).to_string())
    }

    // ------------------------------------------------------------ diagram (spec 05, MT-14a)

    /// Block diagram of the concluded levels (DIA-01 to DIA-03, DIA-05, DIA-07). Endpoints
    /// are `"inputs"`, a cell number or `"R<j>"`; `ands` lists the AND gates (DIA-02).
    pub fn diagram(&self) -> String {
        let netlist = Netlist::partial(&self.matrix, &self.reduction);
        let l = Layout::new(&netlist);
        let end = |e: Endpoint| match e {
            Endpoint::Inputs => json!("inputs"),
            Endpoint::Cell(n) => json!(n),
            Endpoint::Output(j) => json!(format!("R{j}")),
        };
        let blocks: Vec<Value> = l
            .blocks
            .iter()
            .map(|b| {
                json!({"cell": b.cell, "kind": kind_code(b.kind), "row": b.row,
                       "column": b.column, "slot": b.slot})
            })
            .collect();
        let edges: Vec<Value> = l
            .edges
            .iter()
            .map(|e| json!({"from": end(e.from), "to": end(e.to), "label": e.label}))
            .collect();
        let ands: Vec<Value> = netlist
            .signals
            .iter()
            .filter(|s| s.is_and())
            .map(|s| {
                let factors: Vec<String> = s
                    .factors
                    .iter()
                    .map(|f| format!("{}{}", f.var.to_ascii_lowercase(), f.bit))
                    .collect();
                json!({"ident": s.ident(), "factors": factors})
            })
            .collect();
        json!({
            "complete": l.complete,
            "outputWidth": l.output_width,
            "rows": l.rows,
            "andGates": l.and_gates,
            "blocks": blocks,
            "edges": edges,
            "outputs": l.outputs,
            "critical": l.critical,
            "ands": ands,
        })
        .to_string()
    }

    /// Wiring table rows of the concluded levels (DIA-04).
    #[wasm_bindgen(js_name = wiringTable)]
    pub fn wiring_table(&self) -> String {
        let netlist = Netlist::partial(&self.matrix, &self.reduction);
        let rows: Vec<Value> = diagram::wiring_table(&netlist)
            .into_iter()
            .map(|r| {
                json!({"cell": r.cell, "level": r.level, "column": r.column,
                       "inputs": r.inputs, "sum": r.sum, "sumResult": r.sum_result,
                       "carry": r.carry, "carryResult": r.carry_result,
                       "upper": r.upper.iter()
                           .map(|o| json!({"name": o.name, "result": o.result}))
                           .collect::<Vec<_>>()})
            })
            .collect();
        Value::from(rows).to_string()
    }

    /// Height of each column at each level, with the cells formed over it (CMP-18):
    /// concluded levels, then the current level or the result.
    #[wasm_bindgen(js_name = heightTable)]
    pub fn height_table(&self) -> String {
        let rows: Vec<Value> = heights::height_table(&self.reduction)
            .into_iter()
            .map(|r| {
                let kind = match r.kind {
                    RowKind::Level => "level",
                    RowKind::Cpa => "cpa",
                    RowKind::Current => "current",
                    RowKind::Result => "result",
                };
                json!({"level": r.level, "kind": kind, "heights": r.heights,
                       "fa": r.fa, "ha": r.ha, "c73": r.c73, "c154": r.c154, "c315": r.c315})
            })
            .collect();
        Value::from(rows).to_string()
    }

    /// The height table as Markdown (CMP-18), with words in the interface's language:
    /// `{"level", "current", "result"}`.
    #[wasm_bindgen(js_name = heightTableMarkdown)]
    pub fn height_table_markdown(&self, headers_json: &str) -> String {
        let h: Value = serde_json::from_str(headers_json).unwrap_or_default();
        let get = |k: &str| h[k].as_str().unwrap_or(k).to_owned();
        let (level, current, result) = (get("level"), get("current"), get("result"));
        heights::height_table_markdown(
            &heights::height_table(&self.reduction),
            HeightHeaders {
                level: &level,
                current: &current,
                result: &result,
            },
        )
    }

    /// The wiring table as Markdown (DIA-06), with headers in the interface's language:
    /// `{"cell", "level", "column", "sum", "carry"}`.
    #[wasm_bindgen(js_name = wiringTableMarkdown)]
    pub fn wiring_table_markdown(&self, headers_json: &str) -> String {
        let h: Value = serde_json::from_str(headers_json).unwrap_or_default();
        let get = |k: &str| h[k].as_str().unwrap_or(k).to_owned();
        let (cell, level, column, sum, carry, inputs, upper) = (
            get("cell"),
            get("level"),
            get("column"),
            get("sum"),
            get("carry"),
            get("inputs"),
            get("upper"),
        );
        let netlist = Netlist::partial(&self.matrix, &self.reduction);
        diagram::wiring_table_markdown(
            &diagram::wiring_table(&netlist),
            TableHeaders {
                cell: &cell,
                level: &level,
                column: &column,
                sum: &sum,
                carry: &carry,
                inputs: &inputs,
                upper: &upper,
            },
        )
    }

    // ------------------------------------------------- verification and VHDL (MT-14b)

    /// The complete circuit as JSON for [`Verification`], or `undefined` while incomplete
    /// (VER-05).
    pub fn netlist(&self) -> Option<String> {
        Netlist::from_reduction(&self.matrix, &self.reduction)
            .ok()
            .map(|n| netcodec::encode(&n).to_string())
    }

    /// The VHDL files (spec 06) in `language` (`"pt-br"` or `"en"`):
    /// `{"ok": true, "files": [{"name", "contents"}], "board"}`, or `{"ok": false, "error"}`
    /// with `"notComplete"` (VHD-07) or `"invalidName"` (VHD-08). `board` says whether the
    /// DE2 files are among them (spec 10): `{"fits": true}`, or `{"fits": false, "reason":
    /// "tooManyInputs", "bits", "max"}` / `{"fits": false, "reason": "tooWide", "width",
    /// "max"}` (PLA-01).
    pub fn vhdl(&self, name: &str, language: &str) -> String {
        let language = if language == "en" {
            Language::En
        } else {
            Language::PtBr
        };
        let netlist = Netlist::partial(&self.matrix, &self.reduction);
        match vhdl::generate(&self.matrix, &netlist, name, language) {
            Ok(files) => {
                let files: Vec<Value> = files
                    .into_iter()
                    .map(|f| json!({"name": f.name, "contents": f.contents}))
                    .collect();
                let board = match board::fits(&netlist) {
                    Ok(()) => json!({"fits": true}),
                    Err(BoardLimit::TooManyInputs(bits)) => json!({"fits": false,
                        "reason": "tooManyInputs", "bits": bits, "max": board::MAX_INPUT_BITS}),
                    Err(BoardLimit::TooWide(width)) => json!({"fits": false,
                        "reason": "tooWide", "width": width, "max": board::MAX_OUTPUT_WIDTH}),
                };
                json!({"ok": true, "files": files, "board": board})
            }
            Err(e) => json!({"ok": false, "error": match e {
                VhdlError::NotComplete => "notComplete",
                VhdlError::InvalidName => "invalidName",
            }}),
        }
        .to_string()
    }

    #[wasm_bindgen(js_name = helpLog)]
    pub fn help_log(&self) -> String {
        let l = &self.log;
        json!({"hints": l.hints, "nextMoves": l.next_moves, "lowerBound": l.lower_bound,
               "lowerBoundPath": l.lower_bound_path, "solution": l.solution,
               "solutionPath": l.solution_path, "solutionApplied": l.solution_applied,
               "wallace": l.wallace, "wallacePath": l.wallace_path,
               "wallaceApplied": l.wallace_applied, "parhami": l.parhami,
               "parhamiPath": l.parhami_path, "parhamiApplied": l.parhami_applied,
               "optimal": l.optimal,
               "optimalPath": l.optimal_path, "optimalApplied": l.optimal_applied,
               "block": l.block, "optimizer": l.optimizer,
               "optimizerPath": l.optimizer_path, "optimizerApplied": l.optimizer_applied})
        .to_string()
    }

    pub fn undo(&mut self) -> bool {
        self.reduction.undo()
    }

    pub fn redo(&mut self) -> bool {
        self.reduction.redo()
    }
}

/// A verification run (spec 04), driven in chunks by the worker so it can report progress
/// and be cancelled (VER-04). Built from the JSON of [`Session::netlist`].
#[wasm_bindgen]
pub struct Verification {
    verifier: Verifier,
}

#[wasm_bindgen]
impl Verification {
    #[wasm_bindgen(constructor)]
    pub fn new(netlist_json: &str) -> Result<Verification, String> {
        Ok(Verification {
            verifier: Verifier::new(netcodec::decode(netlist_json)?),
        })
    }

    /// Checks up to `max_vectors` more vectors and returns the progress JSON:
    /// `{checked, total, coverage, done, counterexample}`.
    pub fn run(&mut self, max_vectors: f64) -> String {
        // `as` saturates: a huge or infinite budget runs to the end.
        progress_json(&self.verifier.run(max_vectors.max(1.0) as u64))
    }
}

fn progress_json(p: &Progress) -> String {
    let counterexample = p.counterexample.as_ref().map(|ce| {
        let inputs: Vec<Value> = ce
            .inputs
            .iter()
            .map(|(v, x)| json!({"var": v.to_string(), "value": x.to_string()}))
            .collect();
        let diff = ce.differing_bits();
        let differing: Vec<u32> = (0..128).filter(|b| diff >> b & 1 == 1).collect();
        json!({"inputs": inputs, "expected": ce.expected.to_string(),
               "obtained": ce.obtained.to_string(), "differing": differing})
    });
    json!({
        "checked": p.checked,
        "total": p.total,
        "coverage": match p.coverage {
            Coverage::Exhaustive => "exhaustive",
            Coverage::Sample => "sample",
        },
        "done": p.done(),
        "counterexample": counterexample,
    })
    .to_string()
}
