use std::collections::HashSet;

pub fn build_graph(vtx_num: usize, pos_idx: &[i32]) -> Vec<Vec<usize>> {
    let mut g = vec![HashSet::new(); vtx_num];
    let num_faces = pos_idx.len() / 3;

    for i in 0..num_faces {
        let i0 = pos_idx[i * 3 + 0] as usize;
        let i1 = pos_idx[i * 3 + 1] as usize;
        let i2 = pos_idx[i * 3 + 2] as usize;

        g[i0].insert(i1);
        g[i1].insert(i2);
        g[i2].insert(i0);
    }

    g.into_iter().map(|s| s.into_iter().collect()).collect()
}
