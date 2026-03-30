use pyo3::prelude::*;

#[pyfunction]
fn transfer_summary(records: usize, bytes: usize) -> String {
    format!("Transferred {} records ({} bytes)", records, bytes)
}

#[pymodule]
fn fetran(_py: Python<'_>, module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(transfer_summary, module)?)?;
    Ok(())
}
