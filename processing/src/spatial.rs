use anyhow::{bail, Context, Result};
use image::RgbaImage;
use std::borrow::Cow;
use wgpu::util::DeviceExt;

pub struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pub name: String,
}

pub fn has_nvidia_gpu() -> bool {
    instance()
        .enumerate_adapters(wgpu::Backends::VULKAN | wgpu::Backends::DX12)
        .iter()
        .any(|a| a.get_info().vendor == 0x10de)
}

pub fn adapters() -> Vec<String> {
    instance()
        .enumerate_adapters(wgpu::Backends::VULKAN | wgpu::Backends::DX12)
        .into_iter()
        .map(|a| format!("{} ({:?})", a.get_info().name, a.get_info().backend))
        .collect()
}
fn instance() -> wgpu::Instance {
    wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN | wgpu::Backends::DX12,
        ..Default::default()
    })
}
impl Gpu {
    pub fn new(index: Option<usize>) -> Result<Self> {
        let instance = instance();
        let adapter = if let Some(index) = index {
            instance
                .enumerate_adapters(wgpu::Backends::VULKAN | wgpu::Backends::DX12)
                .into_iter()
                .nth(index)
                .context("GPU no disponible; usa --devices")?
        } else {
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: None,
                force_fallback_adapter: false,
            }))
            .context("No hay GPU Vulkan/DirectX12 compatible")?
        };
        let name = format!(
            "{} ({:?})",
            adapter.get_info().name,
            adapter.get_info().backend
        );
        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("Prisma spatial"),
                required_features: wgpu::Features::empty(),
                required_limits: adapter.limits(),
                memory_hints: wgpu::MemoryHints::MemoryUsage,
            },
            None,
        ))
        .context("No se pudo inicializar la GPU")?;
        Ok(Self {
            device,
            queue,
            name,
        })
    }

    pub fn run(
        &self,
        input: &RgbaImage,
        size: (u32, u32),
        engine: &str,
        sharpness: f32,
    ) -> Result<RgbaImage> {
        let device = &self.device;
        if size.0 > device.limits().max_texture_dimension_2d
            || size.1 > device.limits().max_texture_dimension_2d
        {
            bail!("El tamaño supera el límite de texturas de esta GPU");
        }
        device.push_error_scope(wgpu::ErrorFilter::Validation);
        let source = shader_source(engine);
        let mut parser = naga::front::glsl::Frontend::default();
        let mut module = parser
            .parse(
                &naga::front::glsl::Options::from(naga::ShaderStage::Compute),
                &source,
            )
            .map_err(|e| anyhow::anyhow!("Shader {engine}: {e:?}"))?;
        naga::compact::compact(&mut module);
        let info = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)?;
        let wgsl = naga::back::wgsl::write_string(
            &module,
            &info,
            naga::back::wgsl::WriterFlags::EXPLICIT_TYPES,
        )?
        // GLSL barrier() expands all flags in Naga; this compute kernel needs
        // workgroup memory/execution synchronization, not subgroup features.
        .replace("subgroupBarrier();", "workgroupBarrier();");
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(engine),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(wgsl)),
        });
        let texture = |width, height, format, usage| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
            })
        };
        let upload = |tex: &wgpu::Texture, bytes: &[u8], stride| {
            self.queue.write_texture(
                tex.as_image_copy(),
                bytes,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(stride),
                    rows_per_image: None,
                },
                tex.size(),
            )
        };
        let src = texture(
            input.width(),
            input.height(),
            wgpu::TextureFormat::Rgba8Unorm,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        );
        upload(&src, input.as_raw(), input.width() * 4);
        let dst = texture(
            size.0,
            size.1,
            wgpu::TextureFormat::Rgba8Unorm,
            wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_SRC,
        );
        let uniforms = if engine == "nis" {
            nis_constants(input.dimensions(), size, sharpness)
        } else {
            fsr_constants(input.dimensions(), size, engine == "rcas", sharpness)
        };
        let uniform = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&uniforms),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let src_view = src.create_view(&Default::default());
        let dst_view = dst.create_view(&Default::default());
        let mut layout_entries = vec![
            binding(
                0,
                wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            ),
            binding(
                1,
                wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            ),
            binding(2, texture_binding(true)),
            binding(
                3,
                wgpu::BindingType::StorageTexture {
                    access: wgpu::StorageTextureAccess::WriteOnly,
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    view_dimension: wgpu::TextureViewDimension::D2,
                },
            ),
        ];
        let mut entries = vec![
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(&src_view),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(&dst_view),
            },
        ];
        let coefficient_textures = ["coef_scale", "coef_usm"].map(|key| {
            let tex = texture(
                2,
                64,
                wgpu::TextureFormat::Rgba32Float,
                wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            );
            let values = coefficients(key);
            upload(&tex, bytemuck::cast_slice(&values), 32);
            tex
        });
        let coefficient_views = coefficient_textures
            .each_ref()
            .map(|tex| tex.create_view(&Default::default()));
        if engine == "nis" {
            for (i, view) in coefficient_views.iter().enumerate() {
                layout_entries.push(binding(4 + i as u32, texture_binding(false)));
                entries.push(wgpu::BindGroupEntry {
                    binding: 4 + i as u32,
                    resource: wgpu::BindingResource::TextureView(view),
                });
            }
        }
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &layout_entries,
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some(engine),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &entries,
        });
        let stride = (size.0 * 4).div_ceil(256) * 256;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(stride) * u64::from(size.1),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some(engine),
                timestamp_writes: None,
            });
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            let (bw, bh) = if engine == "nis" { (32, 24) } else { (8, 8) };
            pass.dispatch_workgroups(size.0.div_ceil(bw), size.1.div_ceil(bh), 1);
        }
        encoder.copy_texture_to_buffer(
            dst.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(stride),
                    rows_per_image: None,
                },
            },
            dst.size(),
        );
        self.queue.submit(Some(encoder.finish()));
        device.poll(wgpu::Maintain::Wait);
        if let Some(error) = pollster::block_on(device.pop_error_scope()) {
            bail!("Error GPU {engine}: {error}");
        }
        let (sender, receiver) = std::sync::mpsc::channel();
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            let _ = sender.send(r);
        });
        device.poll(wgpu::Maintain::Wait);
        receiver.recv()??;
        let mapped = buffer.slice(..).get_mapped_range();
        let mut bytes = Vec::with_capacity((size.0 * size.1 * 4) as usize);
        for row in mapped.chunks(stride as usize) {
            bytes.extend_from_slice(&row[..(size.0 * 4) as usize]);
        }
        drop(mapped);
        buffer.unmap();
        RgbaImage::from_raw(size.0, size.1, bytes).context("Lectura GPU inválida")
    }
}
fn texture_binding(filterable: bool) -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}
fn binding(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty,
        count: None,
    }
}
fn coefficients(name: &str) -> Vec<f32> {
    // Read the unchanged NVIDIA table, rather than maintaining a second copy.
    let header = include_str!("../vendor/nis/NIS_Config.h");
    let data = header
        .split(&format!(
            "constexpr float {name}[kPhaseCount][kFilterSize] = {{"
        ))
        .nth(1)
        .expect("NIS table")
        .split("};")
        .next()
        .unwrap();
    let values: Vec<f32> = data
        .split(|c: char| c == ',' || c == '{' || c == '}' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .map(|s| s.trim_end_matches('f').parse().expect("NIS coefficient"))
        .collect();
    assert_eq!(values.len(), 512);
    values
}
fn nis_constants(input: (u32, u32), output: (u32, u32), sharpness: f32) -> Vec<u32> {
    // SDR NVScalerUpdateConfig from NVIDIA NIS_Config.h.
    let slider = sharpness - 0.5;
    let max_scale = if slider >= 0.0 { 1.25 } else { 1.75 };
    let min_scale = if slider >= 0.0 { 1.25 } else { 1.0 };
    let strength_min = (0.4 + slider * min_scale * 1.2).max(0.0);
    let limit_min = (0.14 + slider * min_scale * 0.32).max(0.1);
    let floats = [
        2.0 * 1127.0 / 1024.0,
        64.0 / 1024.0,
        2.0,
        1.0 / 8.0,
        1.0,
        1.0 / 255.0,
        0.45,
        1.0 / 0.45,
        strength_min,
        1.6 + slider * max_scale * 1.8 - strength_min,
        limit_min,
        0.5 + slider * min_scale * 0.6 - limit_min,
        input.0 as f32 / output.0 as f32,
        input.1 as f32 / output.1 as f32,
        1.0 / output.0 as f32,
        1.0 / output.1 as f32,
        1.0 / input.0 as f32,
        1.0 / input.1 as f32,
    ];
    let mut words: Vec<u32> = floats.map(f32::to_bits).to_vec();
    words.extend([0, 0, input.0, input.1, 0, 0, output.0, output.1, 0, 0]);
    words
}
fn fsr_constants(input: (u32, u32), output: (u32, u32), rcas: bool, sharpness: f32) -> Vec<u32> {
    let (iw, ih, ow, oh) = (
        input.0 as f32,
        input.1 as f32,
        output.0 as f32,
        output.1 as f32,
    );
    let constants = if rcas {
        [
            2.0f32.powf(-2.0 * (1.0 - sharpness)),
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ]
    } else {
        [
            iw / ow,
            ih / oh,
            0.5 * iw / ow - 0.5,
            0.5 * ih / oh - 0.5,
            1.0 / iw,
            1.0 / ih,
            1.0 / iw,
            -1.0 / ih,
            -1.0 / iw,
            2.0 / ih,
            1.0 / iw,
            2.0 / ih,
            0.0,
            4.0 / ih,
            0.0,
            0.0,
        ]
    };
    let mut words = constants.map(f32::to_bits).to_vec();
    words.extend([output.0, output.1, u32::from(rcas), 0]);
    words
}

pub fn shader_source(engine: &str) -> String {
    match engine {
        "nis" => include_str!("../shaders/nis.glsl")
            .replace("// VENDOR", include_str!("../vendor/nis/NIS_Scaler.h"))
            // Fixed FP32 / 256-thread variant. Naga barrier() includes workgroup memory ordering.
            .replace("#if( kPhaseCount * 2 > NIS_THREAD_GROUP_SIZE )", "#if 0")
            .replace("groupMemoryBarrier(); barrier()", "barrier()")
            // Naga 0.19 requires dynamically indexed array parameters to be references.
            .replace("const NVF pxl[6]", "inout NVF pxl[6]")
            .replace("const NVF p[6][6]", "inout NVF p[6][6]")
            .replace("(NVF p[", "(inout NVF p["),
        _ => include_str!("../shaders/fsr.glsl")
            .replace("// TYPES", include_str!("../vendor/fsr/ffx_a.h"))
            .replace("// VENDOR", include_str!("../vendor/fsr/ffx_fsr1.h"))
            .replace("AF4 FsrEasuRF(AF2 p);", "")
            .replace("AF4 FsrEasuGF(AF2 p);", "")
            .replace("AF4 FsrEasuBF(AF2 p);", "")
            .replace("AF4 FsrRcasLoadF(ASU2 p);", "")
            .replace(
                "void FsrRcasInputF(inout AF1 r,inout AF1 g,inout AF1 b);",
                "",
            ),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn official_shaders_parse() {
        for engine in ["nis", "fsr1", "rcas"] {
            let source = super::shader_source(engine);
            let mut parser = naga::front::glsl::Frontend::default();
            let options = naga::front::glsl::Options::from(naga::ShaderStage::Compute);
            let module = parser
                .parse(&options, &source)
                .unwrap_or_else(|e| panic!("{engine}: {e:?}"));
            naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::all(),
            )
            .validate(&module)
            .unwrap_or_else(|e| panic!("{engine}: {e:?}"));
        }
    }
}
