use wgpu::util::DeviceExt;
use std::borrow::Cow;
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct Dims {
    width: u32,
    height: u32,
    num_faces: u32,
    _pad: u32,
}

pub struct GpuState {
    device: wgpu::Device,
    queue: wgpu::Queue,
    depth_pipeline: wgpu::ComputePipeline,
    fid_pipeline: wgpu::ComputePipeline,
    bary_pipeline: wgpu::ComputePipeline,
}

impl GpuState {
    pub async fn new() -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let instance = wgpu::Instance::default();
        let adapter = instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
        }).await.ok_or("Failed to find an appropriate adapter")?;

        let (device, queue) = adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("hy3d-device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            ..Default::default()
        }, None).await?;

        let depth_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Depth Pass Shader"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(include_str!("shaders/depth_pass.wgsl"))),
        });

        let bary_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Bary Pass Shader"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(include_str!("shaders/bary_pass.wgsl"))),
        });

        let depth_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("Depth Pipeline"),
            layout: None,
            module: &depth_shader,
            entry_point: Some("main_depth"),
            compilation_options: Default::default(),
            cache: None,
        });

        let fid_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("FID Pipeline"),
            layout: None,
            module: &depth_shader, // Same shader file
            entry_point: Some("main_fid"),
            compilation_options: Default::default(),
            cache: None,
        });

        let bary_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("Bary Pipeline"),
            layout: None,
            module: &bary_shader,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });

        Ok(Self { device, queue, depth_pipeline, fid_pipeline, bary_pipeline })
    }

    pub async fn rasterize(
        &self,
        pos: &[f32],
        tri: &[i32],
        resolution: [u32; 2],
        _num_verts: u32,
        num_faces: u32,
    ) -> Result<(Vec<Vec<i32>>, Vec<Vec<Vec<f32>>>), Box<dyn std::error::Error + Send + Sync>> {
        let width = resolution[0];
        let height = resolution[1];
        let num_pixels = (width * height) as usize;

        let vertex_buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Vertex Buffer"),
            contents: bytemuck::cast_slice(pos),
            usage: wgpu::BufferUsages::STORAGE,
        });

        let tri_u32: Vec<u32> = tri.iter().map(|&x| x as u32).collect();
        let face_buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Face Buffer"),
            contents: bytemuck::cast_slice(&tri_u32),
            usage: wgpu::BufferUsages::STORAGE,
        });

        let depth_size = (num_pixels * 4) as u64;
        let depth_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Depth Buffer"),
            size: depth_size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let initial_depth = vec![u32::MAX; num_pixels];
        self.queue.write_buffer(&depth_buffer, 0, bytemuck::cast_slice(&initial_depth));

        let fid_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("FID Buffer"),
            size: depth_size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let initial_fid = vec![0u32; num_pixels];
        self.queue.write_buffer(&fid_buffer, 0, bytemuck::cast_slice(&initial_fid));

        let findices_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Findices Buffer"),
            size: (num_pixels * 4) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });

        let bary_size = (num_pixels * 3 * 4) as u64;
        let bary_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Barycentric Buffer"),
            size: bary_size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });

        let dims = Dims {
            width,
            height,
            num_faces,
            _pad: 0,
        };
        let uniform_buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Uniform Buffer"),
            contents: bytemuck::bytes_of(&dims),
            usage: wgpu::BufferUsages::UNIFORM,
        });

        let depth_bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Depth Bind Group"),
            layout: &self.depth_pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: vertex_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: face_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: depth_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: uniform_buffer.as_entire_binding() },
            ],
        });

        let fid_bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("FID Bind Group"),
            layout: &self.fid_pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: vertex_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: face_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: depth_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: fid_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: uniform_buffer.as_entire_binding() },
            ],
        });

        let bary_bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Bary Bind Group"),
            layout: &self.bary_pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: vertex_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: face_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: fid_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: findices_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: bary_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 5, resource: uniform_buffer.as_entire_binding() },
            ],
        });

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Rasterizer Encoder") });

        {
            let mut cpass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("Depth Pass"), timestamp_writes: None });
            cpass.set_pipeline(&self.depth_pipeline);
            cpass.set_bind_group(0, &depth_bind_group, &[]);
            let workgroups = (num_faces + 255) / 256;
            cpass.dispatch_workgroups(workgroups, 1, 1);
        }

        {
            let mut cpass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("FID Pass"), timestamp_writes: None });
            cpass.set_pipeline(&self.fid_pipeline);
            cpass.set_bind_group(0, &fid_bind_group, &[]);
            let workgroups = (num_faces + 255) / 256;
            cpass.dispatch_workgroups(workgroups, 1, 1);
        }

        {
            let mut cpass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("Bary Pass"), timestamp_writes: None });
            cpass.set_pipeline(&self.bary_pipeline);
            cpass.set_bind_group(0, &bary_bind_group, &[]);
            let workgroups = (num_pixels as u32 + 255) / 256;
            cpass.dispatch_workgroups(workgroups, 1, 1);
        }

        let findices_staging = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Findices Staging"),
            size: (num_pixels * 4) as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let bary_staging = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Bary Staging"),
            size: bary_size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        encoder.copy_buffer_to_buffer(&findices_buffer, 0, &findices_staging, 0, (num_pixels * 4) as u64);
        encoder.copy_buffer_to_buffer(&bary_buffer, 0, &bary_staging, 0, bary_size);

        self.queue.submit(Some(encoder.finish()));

        let (findices_sender, findices_receiver) = futures::channel::oneshot::channel();
        let (bary_sender, bary_receiver) = futures::channel::oneshot::channel();

        let slice_findices = findices_staging.slice(..);
        slice_findices.map_async(wgpu::MapMode::Read, move |v| findices_sender.send(v).unwrap());

        let slice_bary = bary_staging.slice(..);
        slice_bary.map_async(wgpu::MapMode::Read, move |v| bary_sender.send(v).unwrap());

        self.device.poll(wgpu::Maintain::Wait);

        findices_receiver.await.unwrap().unwrap();
        bary_receiver.await.unwrap().unwrap();

        let findices_data = slice_findices.get_mapped_range();
        let findices_vec: Vec<i32> = bytemuck::cast_slice(&findices_data).to_vec();
        drop(findices_data);
        findices_staging.unmap();

        let bary_data = slice_bary.get_mapped_range();
        let bary_vec: Vec<f32> = bytemuck::cast_slice(&bary_data).to_vec();
        drop(bary_data);
        bary_staging.unmap();

        let mut findices_out = Vec::with_capacity(height as usize);
        let mut bary_out = Vec::with_capacity(height as usize);

        for y in 0..height {
            let mut row_indices = Vec::with_capacity(width as usize);
            let mut row_bary = Vec::with_capacity(width as usize);
            for x in 0..width {
                let idx = (y * width + x) as usize;
                row_indices.push(findices_vec[idx]);
                row_bary.push(vec![
                    bary_vec[idx * 3 + 0],
                    bary_vec[idx * 3 + 1],
                    bary_vec[idx * 3 + 2]
                ]);
            }
            findices_out.push(row_indices);
            bary_out.push(row_bary);
        }

        Ok((findices_out, bary_out))
    }
}
