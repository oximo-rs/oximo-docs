//! Imported models, and which cones the MPS, LP, and NL writers accept.
//!
//! Run: cargo run --example io

use oximo::gdp::GdpConeOutput;
use oximo::io;
use oximo::prelude::*;
use oximo::solvers::Highs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    psd_export()?;
    imported_model()?;
    generated_cones()?;
    Ok(())
}

fn psd_export() -> Result<(), Box<dyn std::error::Error>> {
    let m = Model::untyped("PSD export limits");
    symmetric_variable!(m, matrix[2]);
    let positivity = psd_constraint!(m, positivity, &matrix);
    objective!(m, Min, matrix.trace());
    assert!(matches!(io::to_mps_string(&m), Err(io::IoError::Conic)));
    assert!(matches!(io::to_lp_string(&m), Err(io::IoError::Conic)));
    assert!(matches!(io::to_nl_string(&m), Err(io::IoError::Conic)));
    println!("all three writers rejected the active PSD block");

    m.set_psd_active(positivity, false)?;
    for (format, text) in [
        ("MPS", io::to_mps_string(&m)?),
        ("LP", io::to_lp_string(&m)?),
        ("NL", io::to_nl_string(&m)?),
    ] {
        println!("{format}: {} bytes after deactivating PSD", text.len());
    }
    Ok(())
}

fn imported_model() -> Result<(), Box<dyn std::error::Error>> {
    let source = Model::<Highs>::new("exported LP");
    variable!(source, 0.0 <= x <= 4.0);
    objective!(source, Max, 2.0 * x);
    let text = io::to_mps_string(&source)?;

    // Readers return untyped models. Retargeting checks the model against a backend.
    let model = io::read_mps(text.as_bytes())?.retarget::<Highs>()?;
    let result = model.solve(&HighsOptions::default())?;
    println!("imported objective: {:?}", result.objective());
    assert!((result.objective().ok_or("missing objective")?.abs() - 8.0).abs() < 1e-6);
    Ok(())
}

fn generated_cones() -> Result<(), Box<dyn std::error::Error>> {
    let model = Model::untyped("disjunctive disk");
    variable!(model, -5.0 <= x <= 5.0);
    variable!(model, -5.0 <= y <= 5.0);
    let disk = disjunct!(model, disk, |d| {
        constraint!(d, x * x + y * y <= 1.0);
    });
    let point = disjunct!(model, point, |d| {
        constraint!(d, x == 3.0);
        constraint!(d, y == 0.0);
    });
    disjunction!(model, [disk, point]);
    objective!(model, Max, x + y);

    // The default Hull writes the disk as a cone, which these formats cannot hold.
    let conic = model.to_reformulated_gdp_model(Hull::default())?;
    assert!(matches!(
        io::to_lp_string(&conic),
        Err(io::IoError::GeneratedConic)
    ));

    // Algebraic output writes the same cone as a quadratic row.
    let options =
        GdpReformulationOptions::new(Hull::default()).with_cone_output(GdpConeOutput::Algebraic);
    let algebraic = model.to_reformulated_gdp_model(options)?;
    println!("LP: {} bytes", io::to_lp_string(&algebraic)?.len());
    Ok(())
}
