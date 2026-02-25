use wasm_bindgen::prelude::*;
use crate::inpaint::core::{self, InpaintData};

#[wasm_bindgen]
pub struct WasmState {
    memory: Vec<u8>,
}

#[wasm_bindgen]
impl WasmState {
    #[wasm_bindgen(constructor)]
    pub fn new(size: usize) -> Self {
        let layout = std::alloc::Layout::from_size_align(size, 512).unwrap();
        let ptr = unsafe { std::alloc::alloc(layout) };
        let memory = unsafe { Vec::from_raw_parts(ptr, size, size) };
        Self { memory }
    }

    pub fn check_cybernetic_alignment(&self) -> bool {
        let ptr = self.memory.as_ptr() as usize;
        ptr % 512 == 0
    }

    pub fn get_memory_ptr(&self) -> *const u8 {
        self.memory.as_ptr()
    }

    /// Executes inpaint logic. Data is expected to be populated in linear memory.
    /// Offsets are byte offsets.
    pub fn run_inpaint(
        &mut self,
        tex_offset: usize, tex_len: usize,
        mask_offset: usize, mask_len: usize,
        pos_offset: usize, pos_len: usize,
        uv_offset: usize, uv_len: usize,
        pos_idx_offset: usize, pos_idx_len: usize,
        uv_idx_offset: usize, uv_idx_len: usize,
        width: usize, height: usize, channels: usize,
        vtx_num: usize, num_faces: usize,
        method: &str
    ) -> Result<(), String> {
        // Validation
        let mem_len = self.memory.len();
        if tex_offset + tex_len > mem_len || mask_offset + mask_len > mem_len {
            return Err("Memory OOB".into());
        }

        // Helper to get slice
        // Unsafe because we alias mutable memory if we are not careful.
        // But here we just read input and write output.
        // `out_tex` and `out_mask` should be provided?
        // Or we operate in-place?
        // The core function writes to `out_tex`.
        // Let's assume in-place or separate buffer.
        // For simplicity, let's assume offsets point to buffers.

        let mem_ptr = self.memory.as_ptr();

        unsafe {
            let tex_slice = std::slice::from_raw_parts(mem_ptr.add(tex_offset) as *const f32, tex_len / 4);
            let mask_slice = std::slice::from_raw_parts(mem_ptr.add(mask_offset) as *const u8, mask_len);
            let pos_slice = std::slice::from_raw_parts(mem_ptr.add(pos_offset) as *const f32, pos_len / 4);
            let uv_slice = std::slice::from_raw_parts(mem_ptr.add(uv_offset) as *const f32, uv_len / 4);
            let pos_idx_slice = std::slice::from_raw_parts(mem_ptr.add(pos_idx_offset) as *const i32, pos_idx_len / 4);
            let uv_idx_slice = std::slice::from_raw_parts(mem_ptr.add(uv_idx_offset) as *const i32, uv_idx_len / 4);

            // Output buffers - for now assume we write back to texture (in-place?)
            // Or caller provides output offsets?
            // "TS orchestrator will perform direct... writes".
            // Let's assume in-place modification of texture if separate output not provided.
            // But `core` takes `&[f32]` input and `&mut [f32]` output.
            // We can alias if we are careful (Rust forbids mutable alias).
            // So we need separate output buffer.

            // Let's assume the "handshake" implies we write back to the SAME buffer or a known output buffer.
            // I'll add output offsets.
            // But to keep signature simple, let's say we write back to `tex_offset`?
            // `mesh_vertice_inpaint_pure` takes `texture` (input) and `out_tex` (output).
            // If they are same pointer, it might be an issue if logic depends on original values while writing?
            // "initialize": reads mask/tex, sets `vtx_color`.
            // "smoothing": reads/writes `vtx_color`.
            // "fill output": reads `vtx_color`, writes `out_tex`.
            // So In-Place IS SAFE!
            // Because `vtx_color` buffers the state. We don't read `out_tex` during fill.
            // We only read `texture` during init.

            let out_tex_slice = std::slice::from_raw_parts_mut(mem_ptr.add(tex_offset) as *mut f32, tex_len / 4);
            let out_mask_slice = std::slice::from_raw_parts_mut(mem_ptr.add(mask_offset) as *mut u8, mask_len);

            let data = InpaintData {
                texture: tex_slice,
                mask: mask_slice,
                vtx_pos: pos_slice,
                vtx_uv: uv_slice,
                pos_idx: pos_idx_slice,
                uv_idx: uv_idx_slice,
                width, height, channels, vtx_num, num_faces
            };

            core::mesh_vertice_inpaint_pure(&data, method, out_tex_slice, out_mask_slice)
        }
    }
}
