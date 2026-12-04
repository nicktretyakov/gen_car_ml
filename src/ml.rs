use linfa::prelude::*;
use linfa_linear::{FittedLinearRegression, LinearRegression};
use ndarray::{array, Array1, Array2};

pub fn train_model() -> FittedLinearRegression<f64> {
    let records: Array2<f64> = array![[10.0], [20.0], [35.0], [50.0]];
    let targets: Array1<f64> = array![15.0, 28.0, 48.0, 70.0];
    let dataset = Dataset::new(records, targets);

    LinearRegression::default()
        .fit(&dataset)
        .expect("Failed to train ML model")
}

pub fn predict_duration(model: &FittedLinearRegression<f64>, distance: f64) -> f64 {
    let input: Array2<f64> = array![[distance]];
    model.predict(&input)[0]
}
