//! Typed models, retargeting, persistent solves, and complete-model validation.
//!
//! Run: cargo run --example solvers
//!      cargo run --example solvers --features clarabel,scip

use oximo::prelude::*;
use oximo::solvers::Highs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    typed_models()?;
    persistent_solves()?;
    validation()?;
    Ok(())
}

fn typed_models() -> Result<(), Box<dyn std::error::Error>> {
    // A Model<Highs> rejects unsupported constructs at compile time.
    let m = Model::<Highs>::new("typed LP");
    variable!(m, 0.0 <= x <= 10.0);
    objective!(m, Max, x);
    let result = m.solve(&HighsOptions::default())?;
    assert_eq!(result.objective(), Some(10.0));

    // Untyped models accept everything; retargeting checks them for a backend.
    let checked = m.into_untyped().retarget::<Highs>()?;
    assert!(checked.signature().is_linear());

    let conic = Model::untyped("cone");
    variable!(conic, y);
    variable!(conic, t);
    soc_constraint!(conic, cone, [y] <= t);
    objective!(conic, Min, t);
    let Err(error) = conic.retarget::<Highs>() else {
        return Err("HiGHS should not accept a second-order cone".into());
    };
    println!("expected rejection: {error}");
    let conic = error.into_model(); // returned unchanged
    assert!(conic.signature().has_explicit_soc());

    #[cfg(feature = "clarabel")]
    {
        use oximo::solvers::Clarabel;
        // A tuple target accepts what every member solves.
        let both = Model::<(Highs, Clarabel)>::new("portable LP");
        variable!(both, 0.0 <= z <= 3.0);
        objective!(both, Max, z);
        let highs = Highs.solve(&both, &HighsOptions::default())?;
        let clarabel = Clarabel.solve(&both, &ClarabelOptions::default())?;
        for result in [highs, clarabel] {
            assert!((result.objective().ok_or("missing objective")? - 3.0).abs() < 1e-5);
        }
    }
    Ok(())
}

fn persistent_solves() -> Result<(), Box<dyn std::error::Error>> {
    let m = Model::<Highs>::new("persistent LP");
    param!(m, price = 1.0);
    variable!(m, 0.0 <= quantity <= 10.0);
    objective!(m, Max, price * quantity);
    let options = HighsOptions::default();
    let mut solver = m.persistent();
    assert_eq!(solver.solve(&options)?.objective(), Some(10.0));

    // The model can still be edited between solves.
    price.set_param_value(2.0)?;
    assert_eq!(solver.solve(&options)?.objective(), Some(20.0));
    constraint!(m, limit, quantity <= 4.0);
    assert_eq!(solver.solve(&options)?.objective(), Some(8.0));

    // Bind an explicitly created handle, such as one from a configured solver.
    let mut bound = PersistentModel::new(&m, Highs.persistent());
    assert_eq!(bound.solve(&options)?.objective(), Some(8.0));
    Ok(())
}

fn validation() -> Result<(), Box<dyn std::error::Error>> {
    let m = Model::untyped("validated LP");
    variable!(m, 0.0 <= x <= 10.0);
    objective!(m, Max, 2.0 * x);
    let options = HighsOptions::default();
    let mut solver = Highs;
    let validation = solver.validate_model(&m, &options);
    for diagnostic in &validation.errors {
        eprintln!("{}: {}", diagnostic.location(), diagnostic.reason);
    }
    validation.into_result()?;
    let result = solver.solve(&m, &options)?;
    assert_eq!(result.objective(), Some(20.0));
    print!("{}", result.report(&m)?);

    // HiGHS accepts MILP and continuous QP separately, but rejects MIQP.
    let miqp = Model::untyped("unsupported combination");
    variable!(miqp, 0.0 <= n <= 5.0, Int);
    objective!(miqp, Min, (n - 2.0).square());
    let signature = miqp.signature();
    assert!(signature.is_quadratic_objective_only() && signature.has_discrete_variables());
    let rejected = solver.validate_model(&miqp, &options);
    assert!(!rejected.errors.is_empty());
    for diagnostic in &rejected.errors {
        println!(
            "expected rejection: {}: {}",
            diagnostic.location(),
            diagnostic.reason
        );
    }

    // PSD construction is independent of whether the backend supports SDP.
    let sdp = Model::untyped("unsupported PSD");
    symmetric_variable!(sdp, matrix[2]);
    psd_constraint!(sdp, &matrix);
    objective!(sdp, Min, matrix.trace());
    assert!(!solver.validate_model(&sdp, &options).errors.is_empty());

    #[cfg(feature = "clarabel")]
    {
        use oximo::solvers::Clarabel;
        Clarabel
            .validate_model(&m, &ClarabelOptions::default())
            .into_result()?;
        let result = Clarabel.solve(&m, &ClarabelOptions::default())?;
        assert!((result.objective().ok_or("missing Clarabel objective")? - 20.0).abs() < 1e-5);
        println!("Clarabel objective: {:?}", result.objective());
    }
    #[cfg(feature = "scip")]
    {
        use oximo::ScipOptions;
        use oximo::solvers::Scip;
        let mut scip = Scip::new();
        scip.validate_model(&miqp, &ScipOptions::default())
            .into_result()?;
        let result = scip.solve(&miqp, &ScipOptions::default())?;
        assert!(result.objective().ok_or("missing SCIP objective")?.abs() < 1e-5);
        println!("SCIP MIQP objective: {:?}", result.objective());
    }
    Ok(())
}
