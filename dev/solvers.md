+++
title = "Solvers"
description = "Solve oximo models with a variety of solvers."
weight = 4
+++

oximo is solver-agnostic, and provides a variety of backends to solve your optimization models.

Every backend implements the same [`Solver`][Solver] trait, so swapping engines is a one-line change. The general pattern is:

```rust
let result = Backend.solve(&model, &BackendOptions::default())?;
```

`result` is a [`SolverResult`][SolverResult], the same struct regardless of backend.

Every solve captures the parameters used to translate or update the native
problem. A persistent solve refreshes this snapshot even when only an unused
parameter changes and the native problem is reused. Earlier results keep their
own snapshots, and a solve with no solution still retains its captured
parameters. See [Results > Parameter snapshots and scenario queries](../results/#parameter-snapshots-and-scenario-queries)
for queries using saved or current parameter values.

## Choosing a backend

Choose a backend by considering the problem types it supports and the trade-offs it involves, including licensing, installation
requirements, and available diagnostics.
Each backend's section below lists the corresponding Cargo feature flag.

### What each backend solves

In oximo, every constraint, variable domain, and objective is represented as a _function-in-set_ pair.
For example, `ScalarAffine` in `LessThan` represents a linear inequality, `SingleVariable` in `Integer`
represents an integer variable, `ScalarQuadratic` in `ObjectiveSet` represents a quadratic objective,
and `VectorAffine` in `SecondOrderCone` represents a second-order cone constraint created with `soc_constraint!`.

Each table cell describes how the backend handles the corresponding pair:

- **native**: The backend supports the pair natively.
- **native if `...`**: The backend supports the pair when the specified condition holds.
The condition is checked at solve time. For example, `ConeRepresentable` requires a quadratic
constraint to be recognized as a second-order cone.
- **after `...`**: The pair is supported after applying the named reformulation before solving.
For example, `IndicatorBigM` refers to `reformulate_indicators`, and `SosBinary` refers to `reformulate_sos`.
- **-**: The backend does not support the pair.

| Function          | Set                        | [`Highs`][Highs]      | [`Clarabel`][Clarabel]        | [`Scip`][Scip] | [`Gurobi`][Gurobi] | [`Mosek`][Mosek]  | [`Baron`][Baron]      | [`Pounce`][Pounce]                | [`Gams`][Gams]                                                     |
| ----------------- | -------------------------- | --------------------- | ----------------------------- | -------------- | ------------------ | ----------------- | --------------------- | --------------------------------- | ------------------------------------------------------------------ |
| `SingleVariable`  | `Integer`                  | native                | -                             | native         | native             | native            | native                | -                                 | native                                                             |
| `SingleVariable`  | `Binary`                   | native                | -                             | native         | native             | native            | native                | -                                 | native                                                             |
| `SingleVariable`  | `SemiContinuous`           | native                | -                             | native         | native             | -                 | -                     | -                                 | native                                                             |
| `SingleVariable`  | `SemiInteger`              | native                | -                             | native         | native             | -                 | -                     | -                                 | native                                                             |
| `ScalarAffine`    | `LessThan`                 | native                | native                        | native         | native             | native            | native                | native                            | native                                                             |
| `ScalarAffine`    | `GreaterThan`              | native                | native                        | native         | native             | native            | native                | native                            | native                                                             |
| `ScalarAffine`    | `EqualTo`                  | native                | native                        | native         | native             | native            | native                | native                            | native                                                             |
| `ScalarAffine`    | `Interval`                 | native                | native                        | native         | native             | native            | native                | native                            | native                                                             |
| `ScalarAffine`    | `ObjectiveSet`             | native                | native                        | native         | native             | native            | native                | native                            | native                                                             |
| `ScalarQuadratic` | `LessThan`                 | -                     | native if `ConeRepresentable` | native         | native             | native            | native                | native                            | native                                                             |
| `ScalarQuadratic` | `GreaterThan`              | -                     | native if `ConeRepresentable` | native         | native             | native            | native                | native                            | native                                                             |
| `ScalarQuadratic` | `EqualTo`                  | -                     | -                             | native         | native             | native            | native                | native                            | native                                                             |
| `ScalarQuadratic` | `Interval`                 | -                     | -                             | native         | native             | native            | native                | native                            | native                                                             |
| `ScalarQuadratic` | `ObjectiveSet`             | native                | native                        | native         | native             | native            | native                | native                            | native                                                             |
| `ScalarNonlinear` | `LessThan`                 | -                     | -                             | native         | native             | -                 | native                | native                            | native                                                             |
| `ScalarNonlinear` | `GreaterThan`              | -                     | -                             | native         | native             | -                 | native                | native                            | native                                                             |
| `ScalarNonlinear` | `EqualTo`                  | -                     | -                             | native         | native             | -                 | native                | native                            | native                                                             |
| `ScalarNonlinear` | `Interval`                 | -                     | -                             | native         | native             | -                 | native                | native                            | native                                                             |
| `ScalarNonlinear` | `ObjectiveSet`             | -                     | -                             | native         | native             | -                 | native                | native                            | native                                                             |
| `VectorAffine`    | `SecondOrderCone`          | -                     | native                        | native         | native             | native            | native                | native if `SelectedConfiguration` | native                                                             |
| `VectorAffine`    | `RotatedSecondOrderCone`   | -                     | native                        | native         | native             | native            | native                | native if `SelectedConfiguration` | native                                                             |
| `SymmetricAffine` | `PositiveSemidefiniteCone` | -                     | -                             | -              | -                  | native            | -                     | -                                 | -                                                                  |
| `VariableVector`  | `Sos1`                     | after `SosBinary`     | -                             | native         | native             | after `SosBinary` | after `SosBinary`     | -                                 | native                                                             |
| `VariableVector`  | `Sos2`                     | after `SosBinary`     | -                             | native         | native             | after `SosBinary` | after `SosBinary`     | -                                 | native                                                             |
| `Indicator`       | `IndicatorSet`             | after `IndicatorBigM` | -                             | native         | native             | native            | after `IndicatorBigM` | -                                 | native if `SelectedConfiguration`, otherwise after `IndicatorBigM` |

GAMS and POUNCE report the union of supported pairs across all configurations.
The selected sub-solver or algorithm may support a narrower subset at solve time.
Clarabel also supports `SymmetricAffine` in `PositiveSemidefiniteCone` when built
with its [SDP feature and BLAS/LAPACK provider](../installation/#clarabel-sdp).

Expression operators and rules about combining pairs differ by backend:

- [`Highs`][Highs]: all operators. Rejects: HiGHS does not solve quadratic objectives with discrete variables.
- [`Clarabel`][Clarabel]: all operators.
- [`Scip`][Scip]: all operators except `cbrt`, `exp2`, `expm1`, `log2`, `log10`, `log1p`, `tan`, `asin`, `acos`, `atan`, `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh`, `variable-exponent pow`, `atan2`, `min`, `max`, `floor`, `ceil`, `trunc`, `round`, `frac`, `entropy`, `normcdf`, `mod`, `signpower`, `centropy`.
- [`Gurobi`][Gurobi]: all operators except `cbrt`, `expm1`, `log1p`, `asin`, `acos`, `atan`, `sinh`, `cosh`, `asinh`, `acosh`, `atanh`, `atan2`, `floor`, `ceil`, `trunc`, `round`, `frac`, `entropy`, `normcdf`, `mod`, `signpower`, `centropy`.
- [`Mosek`][Mosek]: all operators. Rejects: MOSEK PSD models require continuous variables, an affine objective, affine or conic rows, and no indicators.
- [`Baron`][Baron]: all operators except `cbrt`, `expm1`, `log2`, `log1p`, `tan`, `asin`, `acos`, `sinh`, `cosh`, `asinh`, `acosh`, `atanh`, `atan2`.
- [`Pounce`][Pounce]: all operators except `floor`, `ceil`, `trunc`, `round`, `frac`, `mod`.
- [`Gams`][Gams]: all operators except `cbrt`, `expm1`, `log1p`, `asinh`, `acosh`, `atanh`.

### Typed and untyped models

`Model::<Highs>::new(..)` creates a model for one backend. Adding a construct
the backend cannot solve is a compile error at the line that adds it, so a
second-order cone on a `Model<Highs>` does not compile:

```rust
let m = Model::<Highs>::new("lp");
variable!(m, x);
variable!(m, t);
soc_constraint!(m, cone, [x] <= t); // error: HiGHS cannot solve this pair
```

- A tuple target, `Model::<(Highs, Gurobi)>::new(..)`, accepts only what every
  member solves, and can be solved by each of them.
- `native if` and `after` cells compile, and are checked when solving: an
  unreformulated indicator on a `Model<Highs>` returns an error naming
  `reformulate_indicators`.
- `Model::untyped(..)` accepts everything and checks the model when solving.
  Models read from files are untyped.
- `model.retarget::<Highs>()` checks an untyped model and returns it typed, or
  returns the model with a report of what HiGHS cannot solve.
  `model.into_untyped()` goes back.

Typed or not, every solve checks the complete model against the backend and
its options before translating it.

### Requirements & capabilities

Deployment cost and diagnostic/solve capability per backend.

**✓** = yes/supported; — = no.

| Backend                | License | Separate install | C compiler | Direct interface |  IIS  | Warm start | Sol. pool | Duals  | Parallel |
| ---------------------- | :-----: | :--------------: | :--------: | :--------------: | :---: | :--------: | :-------: | :----: | :------: |
| [`Highs`][Highs]       |  **—**  |      **—**       |     ✓      |      **✓**       |  —†   |   **✓**    |     —     | **✓**  |  **✓**   |
| [`Clarabel`][Clarabel] |  **—**  |      **—**       |   **—**    |      **✓**       |   —   |   **✓**    |     —     | **✓**  |  **✓**   |
| [`Pounce`][Pounce]     |  **—**  |      **—**       |   **—**    |      **✓**       |   —   |   **✓**    |     —     | **✓**  |    —     |
| [`Scip`][Scip]         |  **—**  |      **—**       |   **—**    |      **✓**       |   —   |   **✓**    |   **✓**   | **✓**‡ |  **✓**   |
| [`Gurobi`][Gurobi]     |    ✓    |        ✓         |   **—**    |      **✓**       | **✓** |   **✓**    |   **✓**   | **✓**  |  **✓**   |
| [`Mosek`][Mosek]       |    ✓    |        ✓         |   **—**    |      **✓**       |   —   |   **✓**    |     —     | **✓**  |  **✓**   |
| [`Baron`][Baron]       |    ✓    |        ✓         |   **—**    |        —         | **✓** |     —      |   **✓**   | **✓**  |  **✓**   |
| [`Gams`][Gams]         |    ✓    |        ✓         |   **—**    |        —         |   —   |     —      |  **✓**¶   | **✓**  |  **✓**   |

Column meanings:

- **License:** the underlying solver is commercial and needs a license at runtime. The oximo wrapper crates are all MIT OR Apache-2.0.
- **Direct interface:** talks to the solver in-process. C API/FFI for HiGHS, SCIP, Gurobi, and MOSEK. Pure Rust for Clarabel and POUNCE. BARON and GAMS instead exchange model/result files (`.bar`, `.gms`) with an external executable.
- **C compiler:** whether a C/C++ compiler is required at build time.
- **IIS:** computes an irreducible infeasible set to explain an infeasible model.
- **Warm start:** persistent handle for incremental re-solves.
- **Sol. pool:** returns multiple solutions, best-first.
- **Duals:** shadow prices/reduced costs.
- **Parallel:** solver can solve in parallel.

Footnotes:

- **†** The `highs` crate does not support IIS yet.
- **¶** GAMS's pool and duals come from the underlying sub-solver's GDX output (e.g. CPLEX `solnpool`).
- **‡** SCIP returns LP duals and reduced costs only when it can certify a complete original-model LP solution.

Clarabel's build requirements above describe the base `clarabel` feature.
SDP adds native BLAS/LAPACK dependencies. Compiler and installation requirements
depend on the [selected provider](../installation/#clarabel-sdp).

### Checking model compatibility

A typed model rules out unsupported constructs while you build it. Conditions,
operators, combination rules, and options are checked when solving. To check
them before solving, call `validate_model` with the options you intend to
solve with:

```rust
let m = Model::<Highs>::new("validated");

// ...
let mut solver = Highs;
let options = HighsOptions::default();

let validation = solver.validate_model(&m, &options);
for diagnostic in &validation.errors {
    eprintln!("{}: {}", diagnostic.location(), diagnostic.reason);
}

validation.into_result()?;
let result = solver.solve(&m, &options)?;
```

## HiGHS

[`Highs`][Highs] is enabled with the `highs` Cargo feature. No external solver
install is required, but a C/C++ compiler is needed at build time. Add it with
`cargo add oximo --features highs`.

```rust
use oximo::prelude::*;
use oximo::solvers::Highs;
use std::time::Duration;

let result = Highs.solve(&m, &HighsOptions::default()
    .time_limit(Duration::from_secs(60))
    .threads(4)
    .mip_gap(0.01)
    .verbose(true)
    .method(HighsMethod::Ipm))?;
```

Common [`HighsOptions`][HighsOptions]:

| Method           | Effect                                                              |
| ---------------- | ------------------------------------------------------------------- |
| `.time_limit(d)` | Stop after `d` (`std::time::Duration`)                              |
| `.threads(n)`    | Cap parallelism                                                     |
| `.mip_gap(g)`    | Relative MIP optimality gap (e.g. `0.01` = 1%)                      |
| `.verbose(b)`    | Stream the solver log                                               |
| `.method(m)`     | LP algorithm via [`HighsMethod`][HighsMethod] (`Simplex`, `Ipm`, …) |

## Clarabel

[`Clarabel`][Clarabel] is a conic interior-point solver. The base `clarabel`
feature is pure Rust, requires no external solver installation or license,
and handles continuous LP, QP (convex quadratic objectives), and SOCP models.

```rust
use oximo::prelude::*;
use oximo::solvers::Clarabel;

let result = Clarabel.solve(&m, &ClarabelOptions::default())?;
```

### Semidefinite models

Enable `clarabel-sdp` with BLAS/LAPACK linkage, or select a provider feature
such as `clarabel-sdp-mkl`; see [Installation](../installation/#clarabel-sdp).
This adds continuous SDP with real symmetric affine PSD blocks, linear rows,
and SOC constraints. Objectives may be affine or convex quadratic when
minimizing (concave quadratic when maximizing). General quadratic constraints,
nonlinear expressions, and integer variables are unsupported on this path.

`Clarabel.persistent()` updates compatible numerical data between solves.
Changes to cone structure rebuild the solver. Chordal decomposition,
presolve, or dropped structural zeros can also prevent a native update, in
which case oximo rebuilds automatically.

Primal and PSD dual matrices are available through the
[matrix result accessors](../results/#psd-matrix-results).

## POUNCE

[Pounce][Pounce] is a pure-Rust IPOPT and convex-solver backend. Enable the
`pounce` feature:

```rust
use oximo::prelude::*;
use oximo::pounce::{Pounce, PounceOptions, PounceSolverSelection};

let result = Pounce.solve(&m, &PounceOptions::default())?;
```

### Derivatives

- **Default stable path:** LP/QP/QCP models use exact analytic derivatives,
  including Jacobian rows and the constant Lagrangian Hessian. Nonlinear models
  use compiled tapes with finite-difference nonlinear derivatives and a
  limited-memory L-BFGS Hessian.
- **pounce-enzyme feature:** nightly-only exact gradients, sparse Jacobians,
  and sparse Lagrangian Hessians for nonlinear models. See [Installation > Advanced:
  exact nonlinear derivatives](../installation/#advanced-exact-nonlinear-derivatives).

> Note: `pounce-enzyme` currently requires the `nightly-2026-07-26` toolchain.
> Later nightly toolchains fail. See [rust-lang/rust#160470](https://github.com/rust-lang/rust/issues/160470).

### Automatic routing

`PounceSolverSelection::Auto` is the default. It certifies convexity before
selecting a specialized engine:

- LP and convex QP use the convex IPM.
- SOCP with a convex objective uses the conic IPM, including explicit cones and
  recognized quadratic SOC forms.
- QCP, indefinite QP, and general NLP use the TNLP/builder path.
- Inconclusive convexity checks fall back to NLP.

A numerical failure in an automatically selected LP or detected-SOCP route gets
one NLP attempt. The specialized convex engines currently have no
time-limit hook, with a time limit, Auto uses NLP.

### Options

`PounceOptions` provides dedicated setters and typed builders for POUNCE's
option reference:

```rust
use oximo::pounce::{MuStrategy, PounceOptions, PounceSolverSelection};

let options = PounceOptions::default()
    .tol(1e-8)
    .mu_strategy(MuStrategy::Adaptive)
    .solver_selection(PounceSolverSelection::Auto)
    .presolve(true)
    .linear_solver("feral");

// Escape hatch for an option not exposed by a dedicated setter.
let options = options.set("acceptable_tol", 1e-5);
```

The backend manages `print_level`, `max_cpu_time`, `warm_start_init_point`, and
`hessian_approximation`. Configure those through the corresponding oximo options
or persistent handle.

## SCIP

[`Scip`][Scip] solves LP, MILP, QP, MIQP, QCP, MIQCP, SOCP, MISOCP, NLP,
and MINLP models through `russcip`. Enable `scip` to download bundled SCIP
binaries at build time:

```toml
[dependencies]
oximo = { version = "0.8", features = ["scip"] }
```

```rust
use oximo::prelude::*;
use oximo::solvers::Scip;
use oximo::ScipOptions;

let result = Scip::new().solve(&m, &ScipOptions::default()
    .mip_gap(0.01)
    .node_limit(10_000))?;
```

For an existing SCIP installation, use `scip-system` instead of `scip`. Set
`SCIPOPTDIR` to a SCIP development tree containing `include/scip` headers and
`lib/libscip*`, or let the build find SCIP via `CONDA_PREFIX` or standard system
paths. The system build generates bindings with libclang. The `scip` and
`scip-system` features cannot be combined.

SCIP supports native SOS1/SOS2 sets, affine indicator constraints,
semi-continuous and semi-integer variables, and explicit second-order cones.
Nonlinear expressions support arithmetic, division, constant powers, negation,
abs, sqrt, exp, log, sin, and cos. Nonlinear objectives are translated using
an auxiliary variable and an epigraph or hypograph constraint.

`ScipOptions` includes universal time, thread, and verbosity controls, typed
SCIP limits and tolerances, and `.param(name, value)` for other supported
parameters. `.concurrent(true)` enables SCIP's concurrent solver; the thread
option alone only sets the maximum thread count.

`Scip::new().persistent()` reuses compatible models across solves and accepts
append-only variables and constraints. `solve_detailed` also returns SCIP
statistics and values for columns generated by pricers. `Scip::with_plugins`
registers event handlers, separators, pricers, branching rules, heuristics,
constraint handlers, and node selectors. Custom Rust plugins cannot be used
with concurrent solving.

## Gurobi

[`Gurobi`][Gurobi] uses [`gurobi-rs`](https://crates.io/crates/gurobi-rs) when the
`gurobi` Cargo feature is enabled. It requires a licensed Gurobi installation.
Set `GUROBI_HOME` to the installation directory before building and make sure a
Gurobi license is active.

> Note: Only Gurobi v13 and later are supported.

```toml
[dependencies]
oximo = { version = "0.8", features = ["gurobi"] }
```

```rust
use oximo::prelude::*;
use oximo::solvers::Gurobi;
use std::time::Duration;

let result = Gurobi.solve(&m, &GurobiOptions::default()
    .time_limit(Duration::from_secs(120))
    .mip_focus(1)
    .seed(101))?;
```

Common [`GurobiOptions`][GurobiOptions]:

| Method           | Effect                                                         |
| ---------------- | -------------------------------------------------------------- |
| `.time_limit(d)` | Wall-clock limit                                               |
| `.mip_focus(n)`  | Gurobi `MIPFocus` (1 = feasibility, 2 = optimality, 3 = bound) |
| `.mip_gap(g)`    | Relative MIP optimality gap                                    |
| `.seed(n)`       | Random seed for reproducible runs                              |

## MOSEK

`Mosek` supports LP, MILP, convex QP/MIQP, convex QCP/MIQCP,
SOCP/MISOCP, and continuous SDP models. It requires the `mosek` Cargo feature, a licensed MOSEK
11.2 installation, and `MOSEK_BINDIR_112` when MOSEK is outside its default
location. MOSEK validates the convexity of quadratic data. The backend links
through the [`mosek`](https://crates.io/crates/mosek) crate.

On Windows, setting `MOSEK_BINDIR_112` directly to a path containing spaces can
fail because of an unquoted linker flag in the current `mosek` crate build
script. Create a junction with a space-free path and point the environment
variable at that junction; see [mosek.rust#1](https://github.com/MOSEK/mosek.rust/issues/1).

Only MOSEK 11.2 is currently supported.

```toml
[dependencies]
oximo = { version = "0.8", features = ["mosek"] }
```

```rust
use oximo::prelude::*;
use oximo::solvers::Mosek;
use std::time::Duration;

let result = Mosek.solve(&m, &MosekOptions::default()
    .time_limit(Duration::from_secs(120))
    .threads(4)
    .mio_tol_rel_gap(1e-4))?;
```

`MosekOptions` provides builders for every MOSEK 11.2 parameter. Universal
options such as `time_limit`, `threads`, and `verbose` are applied first.
MOSEK-specific parameter builders are then applied in call order.

### Semidefinite models

The MOSEK backend supports real symmetric affine PSD blocks through the
existing `mosek` feature. The current SDP path requires an affine objective and
accepts linear and SOC constraints alongside PSD blocks. Quadratic objectives
with PSD blocks and mixed integer SDP are rejected; use
`Mosek.validate_model(&m, &options)` before selecting this backend.

`Mosek.persistent()` currently rebuilds SDP tasks on each solve, including
parameter-only changes. Primal and PSD dual matrices use the same
[result accessors and conventions](../results/#psd-matrix-results) as Clarabel.

## BARON

[`Baron`][Baron] is a global solver for LP/MILP/QP/MIQP/QCP/MIQCP/SOCP/MISOCP/
NLP/MINLP models. The oximo adapter supports all of these problem types and
translates explicit second-order cones to BARON's quadratic constraint
representation. It requires the `baron` feature, a licensed BARON installation
on `PATH`, and exchanges model and result files with the external executable.

```toml
[dependencies]
oximo = { version = "0.8", features = ["baron"] }
```

```rust
use oximo::prelude::*;
use oximo::solvers::Baron;

let result = Baron::new().solve(&m, &BaronOptions::default())?;
```

## GAMS

[`Gams`][Gams] requires the `gams` Cargo feature plus a GAMS installation on
`PATH`. It exchanges model and result files with GAMS, which is useful when you
want to route a model through GAMS-managed solvers (CPLEX, BARON, IPOPT,
KNITRO, ...).

For a model containing indicators, select COPT, CPLEX, Gurobi, SCIP, or Xpress
explicitly in `GamsOptions`. The default solver selection is rejected because
indicator handling is sub-solver-specific.

```toml
[dependencies]
oximo = { version = "0.8", features = ["gams"] }
```

```rust
use oximo::prelude::*;
use oximo::solvers::Gams;

let result = Gams::new().solve(&m, &GamsOptions::default())?;
```

See [`GamsOptions`][GamsOptions] and the per-solver option structs in [`oximo::gams`][gams_mod] (`GamsCplexOptions`, `GamsBaronOptions`, `GamsIpoptOptions`, ...) for tuning the underlying solver.

## Nonlinear operators

A backend accepting nonlinear rows does not imply that it can represent every
nonlinear expression; the [operator list](#what-each-backend-solves) above shows
which ones each backend excludes. oximo validates the expressions before solving
and returns [`SolverError::UnsupportedNonlinearOperator`][SolverError] when a
translation is unavailable.

## Next steps

- [Results](../results/): inspect solver status, values, duals, and solution pools
- [Printing & Debugging](../debugging/): print a model as algebra and track down what it actually says
- [I/O](../io/): write your model to MPS, LP or NL for use with external tools

[Solver]: https://docs.rs/oximo/latest/oximo/prelude/trait.Solver.html
[SolverResult]: https://docs.rs/oximo/latest/oximo/prelude/struct.SolverResult.html
[SolverError]: https://docs.rs/oximo/latest/oximo/prelude/enum.SolverError.html
[Model]: https://docs.rs/oximo/latest/oximo/prelude/struct.Model.html
[Highs]: https://docs.rs/oximo/latest/oximo/solvers/struct.Highs.html
[HighsOptions]: https://docs.rs/oximo/latest/oximo/prelude/struct.HighsOptions.html
[HighsMethod]: https://docs.rs/oximo/latest/oximo/prelude/enum.HighsMethod.html
[Clarabel]: https://docs.rs/oximo-clarabel/latest/oximo_clarabel/struct.Clarabel.html
[Pounce]: https://docs.rs/oximo-pounce/latest/oximo_pounce/struct.Pounce.html
[Scip]: https://docs.rs/oximo-scip/latest/oximo_scip/struct.Scip.html
[Gurobi]: https://docs.rs/oximo-gurobi/latest/oximo_gurobi/struct.Gurobi.html
[GurobiOptions]: https://docs.rs/oximo-gurobi/latest/oximo_gurobi/struct.GurobiOptions.html
[Mosek]: https://docs.rs/oximo-mosek/latest/oximo_mosek/struct.Mosek.html
[Baron]: https://docs.rs/oximo-baron/latest/oximo_baron/struct.Baron.html
[Gams]: https://docs.rs/oximo-gams/latest/oximo_gams/struct.Gams.html
[GamsOptions]: https://docs.rs/oximo-gams/latest/oximo_gams/struct.GamsOptions.html
[gams_mod]: https://docs.rs/oximo/latest/oximo/gams/index.html
