#[cfg(feature = "python")]
use pyo3::prelude::*;

pub mod rasterizer;
pub mod inpaint;

#[cfg(target_arch = "wasm32")]
pub mod wasm;

#[cfg(feature = "python")]
#[pymodule]
fn hy3d(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<rasterizer::Rasterizer>()?;
    m.add_function(wrap_pyfunction!(inpaint::mesh_vertice_inpaint, m)?)?;
    Ok(())
}
