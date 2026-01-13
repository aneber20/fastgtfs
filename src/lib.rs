use pyo3::prelude::*;
mod feed;

use feed::Feed;


// Implement the module
#[pymodule]
fn fastgtfs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    
    m.add_class::<Feed>()?;
    Ok(())
}