struct Dims {
    width: u32,
    height: u32,
    num_faces: u32,
    _pad: u32,
};

@group(0) @binding(0) var<storage, read>       vertices : array<vec4<f32>>;
@group(0) @binding(1) var<storage, read>       faces    : array<u32>;
@group(0) @binding(2) var<storage, read_write> depth_buf: array<atomic<u32>>;
@group(0) @binding(3) var<storage, read_write> fid_buf  : array<atomic<u32>>;
@group(0) @binding(4) var<uniform>             dims     : Dims;

fn float_to_u32(f: f32) -> u32 {
    return bitcast<u32>(f);
}

struct TriInfo {
    v0: vec4<f32>, v1: vec4<f32>, v2: vec4<f32>,
    ndc0: vec3<f32>, ndc1: vec3<f32>, ndc2: vec3<f32>,
    min_x: i32, max_x: i32, min_y: i32, max_y: i32,
    area: f32, s0: vec2<f32>, s1: vec2<f32>, s2: vec2<f32>,
    valid: bool,
}

fn get_tri_info(f: u32) -> TriInfo {
    var info: TriInfo;
    info.valid = false;

    let i0 = faces[f * 3 + 0];
    let i1 = faces[f * 3 + 1];
    let i2 = faces[f * 3 + 2];

    info.v0 = vertices[i0];
    info.v1 = vertices[i1];
    info.v2 = vertices[i2];

    info.ndc0 = info.v0.xyz / info.v0.w;
    info.ndc1 = info.v1.xyz / info.v1.w;
    info.ndc2 = info.v2.xyz / info.v2.w;

    let w = f32(dims.width);
    let h = f32(dims.height);

    info.s0 = vec2<f32>((info.ndc0.x + 1.0) * 0.5 * w, (1.0 - info.ndc0.y) * 0.5 * h);
    info.s1 = vec2<f32>((info.ndc1.x + 1.0) * 0.5 * w, (1.0 - info.ndc1.y) * 0.5 * h);
    info.s2 = vec2<f32>((info.ndc2.x + 1.0) * 0.5 * w, (1.0 - info.ndc2.y) * 0.5 * h);

    info.min_x = max(0, i32(floor(min(min(info.s0.x, info.s1.x), info.s2.x))));
    info.max_x = min(i32(dims.width) - 1, i32(ceil(max(max(info.s0.x, info.s1.x), info.s2.x))));
    info.min_y = max(0, i32(floor(min(min(info.s0.y, info.s1.y), info.s2.y))));
    info.max_y = min(i32(dims.height) - 1, i32(ceil(max(max(info.s0.y, info.s1.y), info.s2.y))));

    if (info.min_x > info.max_x || info.min_y > info.max_y) { return info; }

    info.area = (info.s1.x - info.s0.x) * (info.s2.y - info.s0.y) - (info.s1.y - info.s0.y) * (info.s2.x - info.s0.x);

    // Disable back-face culling
    // if (info.area <= 0.0) { return info; }

    if (abs(info.area) < 1e-6) { return info; }

    info.valid = true;
    return info;
}

@compute @workgroup_size(256)
fn main_depth(@builtin(global_invocation_id) gid: vec3<u32>) {
    let f = gid.x;
    if (f >= dims.num_faces) { return; }

    let info = get_tri_info(f);
    if (!info.valid) { return; }

    for (var y = info.min_y; y <= info.max_y; y++) {
        for (var x = info.min_x; x <= info.max_x; x++) {
            let p = vec2<f32>(f32(x) + 0.5, f32(y) + 0.5);

            let w0 = ((info.s1.x - p.x) * (info.s2.y - p.y) - (info.s1.y - p.y) * (info.s2.x - p.x)) / info.area;
            let w1 = ((info.s2.x - p.x) * (info.s0.y - p.y) - (info.s2.y - p.y) * (info.s0.x - p.x)) / info.area;
            let w2 = 1.0 - w0 - w1;

            if (w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0) {
                let z_ndc = w0 * info.ndc0.z + w1 * info.ndc1.z + w2 * info.ndc2.z;
                let z = z_ndc * 0.5 + 0.5;
                let depth_u = float_to_u32(z);
                let idx = u32(y) * dims.width + u32(x);
                atomicMin(&depth_buf[idx], depth_u);
            }
        }
    }
}

@compute @workgroup_size(256)
fn main_fid(@builtin(global_invocation_id) gid: vec3<u32>) {
    let f = gid.x;
    if (f >= dims.num_faces) { return; }

    let info = get_tri_info(f);
    if (!info.valid) { return; }

    for (var y = info.min_y; y <= info.max_y; y++) {
        for (var x = info.min_x; x <= info.max_x; x++) {
            let p = vec2<f32>(f32(x) + 0.5, f32(y) + 0.5);

            let w0 = ((info.s1.x - p.x) * (info.s2.y - p.y) - (info.s1.y - p.y) * (info.s2.x - p.x)) / info.area;
            let w1 = ((info.s2.x - p.x) * (info.s0.y - p.y) - (info.s2.y - p.y) * (info.s0.x - p.x)) / info.area;
            let w2 = 1.0 - w0 - w1;

            if (w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0) {
                let z_ndc = w0 * info.ndc0.z + w1 * info.ndc1.z + w2 * info.ndc2.z;
                let z = z_ndc * 0.5 + 0.5;
                let depth_u = float_to_u32(z);
                let idx = u32(y) * dims.width + u32(x);

                let current_depth = atomicLoad(&depth_buf[idx]);
                if (current_depth == depth_u) {
                    atomicStore(&fid_buf[idx], f + 1u);
                }
            }
        }
    }
}
