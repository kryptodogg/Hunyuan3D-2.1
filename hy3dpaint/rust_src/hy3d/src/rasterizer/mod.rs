pub mod gpu;
#[cfg(feature = "python")]
pub mod interpolate;

use self::gpu::GpuState;
use std::sync::Arc;

#[cfg(feature = "python")]
use pyo3::prelude::*;
#[cfg(feature = "python")]
use numpy::{PyReadonlyArray3, PyReadonlyArray2, PyArray2, PyArray3, PyArray4, PyUntypedArrayMethods};

#[cfg_attr(feature = "python", pyclass)]
pub struct Rasterizer {
    #[allow(dead_code)] state: Arc<GpuState>,
}

#[cfg(feature = "python")]
#[pymethods]
impl Rasterizer {
    #[new]
    fn new() -> PyResult<Self> {
        let state = pollster::block_on(GpuState::new())
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(format!("Failed to init GPU: {}", e)))?;
        Ok(Rasterizer { state: Arc::new(state) })
    }

    fn rasterize<'py>(
        &self,
        py: Python<'py>,
        pos: PyReadonlyArray3<f32>,
        tri: PyReadonlyArray2<i32>,
        resolution: [u32; 2],
    ) -> PyResult<(Bound<'py, PyArray2<i32>>, Bound<'py, PyArray3<f32>>)> {
        let pos_slice = pos.as_slice().unwrap().to_vec();
        let tri_slice = tri.as_slice().unwrap().to_vec();
        let num_verts = pos.shape()[1];
        let num_faces = tri.shape()[0];

        let state = self.state.clone();

        let (findices, barycentric) = py.allow_threads(move || {
            pollster::block_on(state.rasterize(
                &pos_slice,
                &tri_slice,
                resolution,
                num_verts as u32,
                num_faces as u32
            ))
        }).map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(format!("Rasterization failed: {}", e)))?;

        let findices_py = PyArray2::from_vec2_bound(py, &findices).unwrap();
        let bary_py = PyArray3::from_vec3_bound(py, &barycentric).unwrap();

        Ok((findices_py, bary_py))
    }

    fn interpolate<'py>(
        &self,
        py: Python<'py>,
        uv: PyReadonlyArray3<f32>,
        findices: PyReadonlyArray2<i32>,
        barycentric: PyReadonlyArray3<f32>,
        uv_idx: PyReadonlyArray2<i32>,
    ) -> PyResult<Bound<'py, PyArray4<f32>>> {
         interpolate::interpolate(py, uv, findices, barycentric, uv_idx)
    }
}
