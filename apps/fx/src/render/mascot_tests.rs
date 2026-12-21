//! Exercise the real procedural shaders offscreen with Windows' software
//! renderer. A compile-only check cannot detect distorted quad coordinates.
use super::*;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_WARP;

fn check_premultiplied(frame: &[u8]) {
    for (index, pixel) in frame.chunks_exact(4).enumerate() {
        assert!(pixel[..3].iter().all(|&channel| channel <= pixel[3]), "RGB exceeds alpha at pixel {index}: {pixel:?}");
    }
}

#[test]
fn sprite_atlases_are_premultiplied() {
    for atlas in [
        santa::ATLAS_RGBA,
        santa::SCENES_ATLAS_RGBA,
        santa::SPEECH_ATLAS_RGBA,
        santa::SLEIGH_ATLAS_RGBA,
        santa::CD_ATLAS_RGBA,
        seasonal_mascot::CAT_ATLAS_RGBA,
        seasonal_mascot::FOX_ATLAS_RGBA,
        seasonal_mascot::FROG_ATLAS_RGBA,
    ] {
        check_premultiplied(atlas);
    }
}

#[test]
fn effects_keep_their_shape_when_animation_parameters_change() -> Result<()> {
    // Exercise every FX entry point without reading or writing the user's shader cache.
    let code = Code::from_blobs(Code::compile_all()?);
    let picture = include_str!("../picture.hlsl");
    for entry in [s!("capVertex"), s!("coverVertex"), s!("snowmanVertex"), s!("writingVertex")] {
        compile_from(picture, s!("picture.hlsl"), entry, s!("vs_4_0"))?;
    }
    for entry in [s!("lieFragment"), s!("showFragment"), s!("capFragment"), s!("copyFragment"), s!("snowmanFragment"), s!("writingFragment")] {
        compile_from(picture, s!("picture.hlsl"), entry, s!("ps_4_0"))?;
    }
    for side in [96, 120, 144] {
        check_effects(side, &code)?;
    }
    Ok(())
}

impl Surface {
    /// Two 96-DIP quads on opaque black so the test can measure their edges independently of wallpaper.
    pub(crate) fn draw_mascot_probe(&self, gpu: &Gpu) -> Result<()> {
        unsafe {
            let ctx = &gpu.context;
            ctx.OMSetRenderTargets(Some(&[Some(self.target_view.clone())]), None);
            ctx.ClearRenderTargetView(&self.target_view, &[0.0, 0.0, 0.0, 1.0]);
            ctx.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: 192.0, Height: 96.0, MaxDepth: 1.0, ..Default::default() }]));
            ctx.RSSetState(&gpu.raster);
            ctx.OMSetBlendState(&gpu.blend, None, u32::MAX);
            ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
            let mut data: Uniforms = std::mem::zeroed();
            data.view_size = [192.0, 96.0];
            data.scale = 1.0;
            data.snowball_opacity = 1.0;
            data.light = [1.0; 4];
            gpu.write(&gpu.uniforms, &data)?;
            let constants = [Some(gpu.uniforms.clone()), Some(gpu.placement.clone())];
            ctx.VSSetConstantBuffers(0, Some(&constants));
            ctx.PSSetConstantBuffers(0, Some(&constants));
            ctx.VSSetShader(&gpu.santa_vertex, None);
            for (shader, x, ground, padding) in [(&gpu.santa_aura_fragment, 48.0, 7.0, [0.65, 0.5]), (&gpu.snowball_fragment, 144.0, 0.5, [7.0, 0.0])]
            {
                gpu.write(&gpu.placement, &Placement { anchor: [x, 0.0], size: [96.0; 2], angle: 0.0, ground, padding })?;
                ctx.PSSetShader(shader, None);
                ctx.Draw(4, 0);
            }
            self.swap_chain.Present(1, DXGI_PRESENT(0)).ok()
        }
    }
}

fn check_effects(side: u32, code: &Code) -> Result<()> {
    unsafe {
        let (mut device, mut context) = (None, None);
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_WARP,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            Some(&mut context),
        )?;
        let device = device.unwrap();
        let ctx = context.unwrap();
        let desc = D3D11_TEXTURE2D_DESC {
            Width: side,
            Height: side,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
            ..Default::default()
        };
        let (mut target, mut readback, mut view) = (None, None, None);
        device.CreateTexture2D(&desc, None, Some(&mut target))?;
        let target = target.unwrap();
        device.CreateTexture2D(
            &D3D11_TEXTURE2D_DESC { Usage: D3D11_USAGE_STAGING, BindFlags: 0, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, ..desc },
            None,
            Some(&mut readback),
        )?;
        let readback = readback.unwrap();
        device.CreateRenderTargetView(&target, None, Some(&mut view))?;
        let view = view.unwrap();
        ctx.OMSetRenderTargets(Some(&[Some(view.clone())]), None);
        ctx.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: side as f32, Height: side as f32, MaxDepth: 1.0, ..Default::default() }]));
        let mut raster = None;
        device.CreateRasterizerState(
            &D3D11_RASTERIZER_DESC { FillMode: D3D11_FILL_SOLID, CullMode: D3D11_CULL_NONE, DepthClipEnable: true.into(), ..Default::default() },
            Some(&mut raster),
        )?;
        ctx.RSSetState(raster.as_ref());
        ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
        let vs = vertex_shader(&device, &code.santa_vertex)?;
        ctx.VSSetShader(&vs, None);
        let ball = pixel_shader(&device, &code.snowball_fragment)?;
        let halo = pixel_shader(&device, &code.santa_aura_fragment)?;
        let uniforms = dynamic_buffer(&device, size_of::<Uniforms>(), D3D11_BIND_CONSTANT_BUFFER)?;
        let placement = dynamic_buffer(&device, size_of::<Placement>(), D3D11_BIND_CONSTANT_BUFFER)?;
        let constants = [Some(uniforms.clone()), Some(placement.clone())];
        ctx.VSSetConstantBuffers(0, Some(&constants));
        ctx.PSSetConstantBuffers(0, Some(&constants));
        let update = |data: Uniforms| -> Result<()> {
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            ctx.Map(&uniforms, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut mapped))?;
            mapped.pData.cast::<Uniforms>().write(data);
            ctx.Unmap(&uniforms, 0);
            Ok(())
        };
        // Uniforms is a repr(C) block of numbers and arrays only.
        let mut data: Uniforms = std::mem::zeroed();
        data.view_size = [96.0; 2];
        data.scale = side as f32 / 96.0;
        data.snowball_opacity = 1.0;
        data.light = [1.0; 4];
        update(data)?;

        let render = |shader: &ID3D11PixelShader, span, ground| -> Result<Vec<u8>> {
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            ctx.Map(&placement, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut mapped))?;
            mapped.pData.cast::<Placement>().write(Placement { anchor: [48.0, 0.0], size: [96.0; 2], angle: 0.0, ground, padding: span });
            ctx.Unmap(&placement, 0);
            ctx.ClearRenderTargetView(&view, &[0.0; 4]);
            ctx.PSSetShader(shader, None);
            ctx.Draw(4, 0);
            ctx.CopyResource(&readback, &target);
            ctx.Map(&readback, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
            let stride = side as usize * 4;
            let mut pixels = vec![0; stride * side as usize];
            for (y, row) in pixels.chunks_exact_mut(stride).enumerate() {
                let src = mapped.pData.cast::<u8>().add(mapped.RowPitch as usize * y);
                std::ptr::copy_nonoverlapping(src, row.as_mut_ptr(), stride);
            }
            ctx.Unmap(&readback, 0);
            check_premultiplied(&pixels);
            Ok(pixels)
        };
        let capture = |name: &str, frame: &[u8]| {
            if let Some(dir) = std::env::var_os("DRIFTDOCK_CAPTURE_DIR") {
                let file = std::path::PathBuf::from(dir).join(format!("{name}-{side}x{side}.rgba"));
                std::fs::write(file, frame).expect("write premultiplied RGBA frame");
            }
        };
        let width = side as usize;
        let center = width * width / 2;
        capture("aura", &render(&halo, [0.65, 0.5], 7.0)?);
        capture("roll", &render(&ball, [7.0, 0.0], 0.5)?);
        capture("hidden", &render(&ball, [-7.0, 0.0], 0.5)?);
        capture("pop", &render(&ball, [-7.0, 1.0], 1.0)?);
        for angle in [0.0, -7.0, 7.0, 12.5] {
            let frame = render(&ball, [angle, 0.0], 0.5)?;
            let row = &frame[center * 4..(center + width) * 4];
            let diameter = row.chunks_exact(4).filter(|pixel| pixel[3] > 128).count();
            assert!((width * 60 / 96..=width * 83 / 96).contains(&diameter), "diameter {diameter} at {angle} radians");
            if angle == 7.0 {
                let rim = row.chunks_exact(4).find(|pixel| pixel[3] >= 220).unwrap();
                assert!(rim[0] < 180 && rim[2] > rim[0] + 30, "icy rim lost contrast: {rim:?}");
            }
        }
        let frost = render(&halo, [0.8, 0.8], 107.0)?;
        let blossom = render(&halo, [0.8, 0.8], 407.0)?;
        assert_ne!(frost, blossom);
        for frame in [frost, blossom] {
            assert!(frame[(center + width / 2) * 4 + 3] > 30);
            for (index, pixel) in frame.chunks_exact(4).enumerate() {
                let x = index % width;
                let y = index / width;
                let dx = (x as f32 + 0.5) / side as f32 - 0.5;
                let dy = (y as f32 + 0.5) / side as f32 - 0.5;
                if dx * dx + dy * dy >= 0.48 * 0.48 {
                    assert_eq!(pixel, [0; 4], "visible aura edge at {x},{y}");
                }
            }
        }
        data.snowball_opacity = 0.5;
        update(data)?;
        let half = render(&ball, [7.0, 0.0], 0.5)?;
        assert!((127..=128).contains(&half[(center + width / 2) * 4 + 3]));
        data.snowball_opacity = 1.0;
        data.debug_quads = 1.0;
        update(data)?;
        let outlined = render(&halo, [0.8, 0.8], 107.0)?;
        assert_eq!(&outlined[..4], &[255, 0, 255, 255]);
        let outlined_ball = render(&ball, [7.0, 0.0], 0.5)?;
        assert_eq!(&outlined_ball[..4], &[0, 255, 255, 255]);
        capture("debug-aura", &outlined);
        capture("debug-roll", &outlined_ball);
        Ok(())
    }
}
