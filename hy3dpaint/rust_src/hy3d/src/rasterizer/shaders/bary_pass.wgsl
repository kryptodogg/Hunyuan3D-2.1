struct Dims {
    width: u32,
    height: u32,
    num_faces: u32,
    _pad: u32,
};

@group(0) @binding(0) var<storage, read>       vertices   : array<vec4<f32>>;
@group(0) @binding(1) var<storage, read>       faces      : array<u32>;
@group(0) @binding(2) var<storage, read>       fid_buf    : array<u32>; // Atomic in prev pass, now read as u32
@group(0) @binding(3) var<storage, read_write> findices   : array<i32>;
@group(0) @binding(4) var<storage, read_write> barycentric: array<f32>;
@group(0) @binding(5) var<uniform>             dims       : Dims;

@compute @workgroup_size(256)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let idx = gid.x;
    if (idx >= dims.width * dims.height) { return; }

    let fid_raw = fid_buf[idx];
    if (fid_raw == 0u) {
        findices[idx] = 0;
        barycentric[idx * 3 + 0] = 0.0;
        barycentric[idx * 3 + 1] = 0.0;
        barycentric[idx * 3 + 2] = 0.0;
        return;
    }

    let f = fid_raw - 1u;
    findices[idx] = i32(fid_raw);

    let i0 = faces[f * 3 + 0];
    let i1 = faces[f * 3 + 1];
    let i2 = faces[f * 3 + 2];

    let v0 = vertices[i0];
    let v1 = vertices[i1];
    let v2 = vertices[i2];

    let ndc0 = v0.xyz / v0.w;
    let ndc1 = v1.xyz / v1.w;
    let ndc2 = v2.xyz / v2.w;

    let w = f32(dims.width);
    let h = f32(dims.height);

    let s0 = vec2<f32>((ndc0.x + 1.0) * 0.5 * w, (1.0 - ndc0.y) * 0.5 * h);
    let s1 = vec2<f32>((ndc1.x + 1.0) * 0.5 * w, (1.0 - ndc1.y) * 0.5 * h);
    let s2 = vec2<f32>((ndc2.x + 1.0) * 0.5 * w, (1.0 - ndc2.y) * 0.5 * h);

    let area = (s1.x - s0.x) * (s2.y - s0.y) - (s1.y - s0.y) * (s2.x - s0.x);

    let y = f32(idx / dims.width) + 0.5;
    let x = f32(idx % dims.width) + 0.5;
    let p = vec2<f32>(x, y);

    let w0 = ((s1.x - p.x) * (s2.y - p.y) - (s1.y - p.y) * (s2.x - p.x)) / area;
    let w1 = ((s2.x - p.x) * (s0.y - p.y) - (s2.y - p.y) * (s0.x - p.x)) / area;
    let w2 = 1.0 - w0 - w1;

    let inv_w0 = w0 / v0.w;
    let inv_w1 = w1 / v1.w;
    let inv_w2 = w2 / v2.w;
    let sum_inv_w = inv_w0 + inv_w1 + inv_w2;

    let b0 = inv_w0 / sum_inv_w;
    let b1 = inv_w1 / sum_inv_w;
    let b2 = inv_w2 / sum_inv_w;

    barycentric[idx * 3 + 0] = b0;
    barycentric[idx * 3 + 1] = b1;
    barycentric[idx * 3 + 2] = b2;
}
