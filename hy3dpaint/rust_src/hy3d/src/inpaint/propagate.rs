use std::collections::VecDeque;

fn calculate_distance_weight(p0: &[f32], p1: &[f32]) -> f32 {
    let dx = p0[0] - p1[0];
    let dy = p0[1] - p1[1];
    let dz = p0[2] - p1[2];
    let dist = (dx * dx + dy * dy + dz * dz).sqrt();
    let dist_clamped = dist.max(1e-4);
    let w = 1.0 / dist_clamped;
    w * w
}

pub fn perform_smoothing(
    vtx_pos: &[f32],
    graph: &[Vec<usize>],
    vtx_mask: &mut [f32],
    vtx_color: &mut [f32],
    channels: usize,
    uncolored_vtxs: &[usize],
) {
    let mut smooth_count = 2;
    let mut last_uncolored_count = 0;

    while smooth_count > 0 {
        let mut uncolored_count = 0;

        for &vtx_idx in uncolored_vtxs {
            let mut sum_color = vec![0.0; channels];
            let mut total_weight = 0.0;

            let p0 = &vtx_pos[vtx_idx*3..(vtx_idx+1)*3];

            for &nb_idx in &graph[vtx_idx] {
                if vtx_mask[nb_idx] > 0.0 {
                    let p1 = &vtx_pos[nb_idx*3..(nb_idx+1)*3];
                    let w = calculate_distance_weight(p0, p1);

                    for c in 0..channels {
                        sum_color[c] += vtx_color[nb_idx*channels + c] * w;
                    }
                    total_weight += w;
                }
            }

            if total_weight > 0.0 {
                for c in 0..channels {
                    vtx_color[vtx_idx*channels + c] = sum_color[c] / total_weight;
                }
                vtx_mask[vtx_idx] = 1.0;
            } else {
                uncolored_count += 1;
            }
        }

        if last_uncolored_count == uncolored_count {
            smooth_count -= 1;
        } else {
            smooth_count += 1;
        }
        last_uncolored_count = uncolored_count;

        if smooth_count > 100 { break; }
    }
}

pub fn perform_forward(
    vtx_pos: &[f32],
    graph: &[Vec<usize>],
    vtx_mask: &mut [f32],
    vtx_color: &mut [f32],
    channels: usize,
) {
    let mut active_vtxs = VecDeque::new();

    for i in 0..graph.len() {
        if vtx_mask[i] == 1.0 {
            active_vtxs.push_back(i);
        }
    }

    while !active_vtxs.is_empty() {
        let mut pending = VecDeque::new();

        while let Some(vtx_idx) = active_vtxs.pop_front() {
            let p0 = &vtx_pos[vtx_idx*3..(vtx_idx+1)*3];

            for &nb_idx in &graph[vtx_idx] {
                if vtx_mask[nb_idx] > 0.0 { continue; }

                let p1 = &vtx_pos[nb_idx*3..(nb_idx+1)*3];
                let w = calculate_distance_weight(p0, p1);

                for c in 0..channels {
                    vtx_color[nb_idx*channels + c] += vtx_color[vtx_idx*channels + c] * w;
                }

                if vtx_mask[nb_idx] == 0.0 {
                    pending.push_back(nb_idx);
                }
                vtx_mask[nb_idx] -= w;
            }
        }

        while let Some(vtx_idx) = pending.pop_front() {
            let weight = -vtx_mask[vtx_idx];
            if weight > 0.0 {
                for c in 0..channels {
                    vtx_color[vtx_idx*channels + c] /= weight;
                }
                vtx_mask[vtx_idx] = 1.0;
                active_vtxs.push_back(vtx_idx);
            }
        }
    }
}
