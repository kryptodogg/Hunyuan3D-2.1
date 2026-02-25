use pyo3::prelude::*;
use numpy::{PyReadonlyArray3, PyReadonlyArray2, PyArray4, PyArrayMethods};

pub fn interpolate<'py>(
    py: Python<'py>,
    uv: PyReadonlyArray3<f32>,
    findices: PyReadonlyArray2<i32>,
    barycentric: PyReadonlyArray3<f32>,
    uv_idx: PyReadonlyArray2<i32>,
) -> PyResult<Bound<'py, PyArray4<f32>>> {
    let uv = uv.as_array();
    let findices = findices.as_array();
    let bary = barycentric.as_array();
    let uv_idx = uv_idx.as_array();

    let h = findices.shape()[0];
    let w = findices.shape()[1];
    let c = uv.shape()[2];

    let out = PyArray4::<f32>::zeros_bound(py, [1, h, w, c], false);
    let out_slice = unsafe { out.as_slice_mut().unwrap() };

    for y in 0..h {
        for x in 0..w {
            let f_idx = findices[[y, x]];
            let offset = ((0 * h + y) * w + x) * c;

            if f_idx > 0 {
                let f = (f_idx - 1) as usize;

                let i0 = uv_idx[[f, 0]] as usize;
                let i1 = uv_idx[[f, 1]] as usize;
                let i2 = uv_idx[[f, 2]] as usize;

                let b0 = bary[[y, x, 0]];
                let b1 = bary[[y, x, 1]];
                let b2 = bary[[y, x, 2]];

                for k in 0..c {
                    let u0 = uv[[0, i0, k]];
                    let u1 = uv[[0, i1, k]];
                    let u2 = uv[[0, i2, k]];

                    let val = u0 * b0 + u1 * b1 + u2 * b2;
                    out_slice[offset + k] = val;
                }
            }
        }
    }

    Ok(out)
}
