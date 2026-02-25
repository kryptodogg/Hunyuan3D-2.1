use crate::inpaint::{graph, propagate};

pub struct InpaintData<'a> {
    pub texture: &'a [f32],
    pub mask: &'a [u8],
    pub vtx_pos: &'a [f32],
    pub vtx_uv: &'a [f32],
    pub pos_idx: &'a [i32],
    pub uv_idx: &'a [i32],
    pub width: usize,
    pub height: usize,
    pub channels: usize,
    pub vtx_num: usize,
    pub num_faces: usize,
}

pub fn mesh_vertice_inpaint_pure(
    data: &InpaintData,
    method: &str,
    out_tex: &mut [f32],
    out_mask: &mut [u8],
) -> Result<(), String> {
    let mut vtx_mask = vec![0.0f32; data.vtx_num];
    let mut vtx_color = vec![0.0f32; data.vtx_num * data.channels];
    let mut uncolored_vtxs = Vec::new();

    // Initialize
    for i in 0..data.num_faces {
        for k in 0..3 {
            let v_idx = data.pos_idx[i * 3 + k] as usize;
            let uv_i = data.uv_idx[i * 3 + k] as usize;

            let u_raw = data.vtx_uv[uv_i * 2 + 0];
            let v_raw = data.vtx_uv[uv_i * 2 + 1];

            let col = (u_raw * (data.width as f32 - 1.0)).round() as isize;
            let row = ((1.0 - v_raw) * (data.height as f32 - 1.0)).round() as isize;

            if row >= 0 && row < data.height as isize && col >= 0 && col < data.width as isize {
                let r = row as usize;
                let c_idx = col as usize;
                let mask_idx = r * data.width + c_idx;

                if data.mask[mask_idx] > 0 {
                    vtx_mask[v_idx] = 1.0;
                    for ch in 0..data.channels {
                        vtx_color[v_idx * data.channels + ch] = data.texture[mask_idx * data.channels + ch];
                    }
                }
            }
        }
    }

    if method == "smooth" {
        for i in 0..data.vtx_num {
            if vtx_mask[i] == 0.0 {
                uncolored_vtxs.push(i);
            }
        }
    }

    let graph = graph::build_graph(data.vtx_num, data.pos_idx);

    if method == "smooth" {
        propagate::perform_smoothing(data.vtx_pos, &graph, &mut vtx_mask, &mut vtx_color, data.channels, &uncolored_vtxs);
    } else if method == "forward" {
        propagate::perform_forward(data.vtx_pos, &graph, &mut vtx_mask, &mut vtx_color, data.channels);
    } else {
        return Err("Invalid method".to_string());
    }

    // Fill Output
    // Assume out_tex and out_mask are already initialized with input data by caller if needed.
    // Or we copy here?
    // The "pure" function should probably just write results.
    // But original logic fills back to texture.
    // Let's assume out_tex contains original texture data initially.

    for i in 0..data.num_faces {
        for k in 0..3 {
            let v_idx = data.pos_idx[i * 3 + k] as usize;
            let uv_i = data.uv_idx[i * 3 + k] as usize;

            if vtx_mask[v_idx] == 1.0 {
                let u_raw = data.vtx_uv[uv_i * 2 + 0];
                let v_raw = data.vtx_uv[uv_i * 2 + 1];

                let col = (u_raw * (data.width as f32 - 1.0)).round() as isize;
                let row = ((1.0 - v_raw) * (data.height as f32 - 1.0)).round() as isize;

                if row >= 0 && row < data.height as isize && col >= 0 && col < data.width as isize {
                    let r = row as usize;
                    let c_idx = col as usize;
                    let p_idx = r * data.width + c_idx;

                    for ch in 0..data.channels {
                        out_tex[p_idx * data.channels + ch] = vtx_color[v_idx * data.channels + ch];
                    }
                    out_mask[p_idx] = 255;
                }
            }
        }
    }

    Ok(())
}
