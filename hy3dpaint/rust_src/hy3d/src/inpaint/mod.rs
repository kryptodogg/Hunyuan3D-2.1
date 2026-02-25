#[cfg(feature = "python")]
use pyo3::prelude::*;
#[cfg(feature = "python")]
use numpy::{PyReadonlyArray2, PyReadonlyArray3, PyArray2, PyArray3, PyArrayMethods, PyUntypedArrayMethods};

mod graph;
mod propagate;
pub mod core;

#[cfg(feature = "python")]
#[pyfunction]
#[pyo3(name = "meshVerticeInpaint", signature = (texture, mask, vtx_pos, vtx_uv, pos_idx, uv_idx, method="smooth"))]
pub fn mesh_vertice_inpaint<'py>(
    py: Python<'py>,
    texture: PyReadonlyArray3<f32>,
    mask: PyReadonlyArray2<u8>,
    vtx_pos: PyReadonlyArray2<f32>,
    vtx_uv: PyReadonlyArray2<f32>,
    pos_idx: PyReadonlyArray2<i32>,
    uv_idx: PyReadonlyArray2<i32>,
    method: &str,
) -> PyResult<(Bound<'py, PyArray3<f32>>, Bound<'py, PyArray2<u8>>)> {
    let texture_arr = texture.as_array();
    let mask_arr = mask.as_array();

    let h = texture_arr.shape()[0];
    let w = texture_arr.shape()[1];
    let c = texture_arr.shape()[2];

    // Create output copies initialized with input data
    let out_tex = PyArray3::from_array_bound(py, &texture_arr);
    let out_mask = PyArray2::from_array_bound(py, &mask_arr);

    let mut out_tex_view = unsafe { out_tex.as_array_mut() };
    let mut out_mask_view = unsafe { out_mask.as_array_mut() };

    let texture_slice = texture.as_slice().unwrap();
    let mask_slice = mask.as_slice().unwrap();
    let vtx_pos_slice = vtx_pos.as_slice().unwrap();
    let vtx_uv_slice = vtx_uv.as_slice().unwrap();
    let pos_idx_slice = pos_idx.as_slice().unwrap();
    let uv_idx_slice = uv_idx.as_slice().unwrap();

    let out_tex_slice = out_tex_view.as_slice_mut().unwrap();
    let out_mask_slice = out_mask_view.as_slice_mut().unwrap();

    let data = core::InpaintData {
        texture: texture_slice,
        mask: mask_slice,
        vtx_pos: vtx_pos_slice,
        vtx_uv: vtx_uv_slice,
        pos_idx: pos_idx_slice,
        uv_idx: uv_idx_slice,
        width: w,
        height: h,
        channels: c,
        vtx_num: vtx_pos.shape()[0],
        num_faces: pos_idx.shape()[0],
    };

    core::mesh_vertice_inpaint_pure(&data, method, out_tex_slice, out_mask_slice)
        .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e))?;

    Ok((out_tex, out_mask))
}
