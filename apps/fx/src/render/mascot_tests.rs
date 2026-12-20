//! Exercise the real procedural shaders offscreen with Windows' software
//! renderer. A compile-only check cannot detect distorted quad coordinates.
use super::*;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_WARP;

const SIDE: u32 = 96;

#[test]
fn effects_keep_their_shape_when_animation_parameters_change() -> Result<()> {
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
            Width: SIDE,
            Height: SIDE,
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
        ctx.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: SIDE as f32, Height: SIDE as f32, MaxDepth: 1.0, ..Default::default() }]));
        let mut raster = None;
        device.CreateRasterizerState(
            &D3D11_RASTERIZER_DESC { FillMode: D3D11_FILL_SOLID, CullMode: D3D11_CULL_NONE, DepthClipEnable: true.into(), ..Default::default() },
            Some(&mut raster),
        )?;
        ctx.RSSetState(raster.as_ref());
        ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
        let vs = vertex_shader(&device, &compile(s!("santaVertex"), s!("vs_4_0"))?)?;
        ctx.VSSetShader(&vs, None);
        let ps = |entry| pixel_shader(&device, &compile(entry, s!("ps_4_0"))?);
        let ball = ps(s!("snowballFragment"))?;
        let halo = ps(s!("santaAuraFragment"))?;
        let _atlas = ps(s!("santaFragment"))?;
        let uniforms = dynamic_buffer(&device, size_of::<Uniforms>(), D3D11_BIND_CONSTANT_BUFFER)?;
        let placement = dynamic_buffer(&device, size_of::<Placement>(), D3D11_BIND_CONSTANT_BUFFER)?;
        let constants = [Some(uniforms.clone()), Some(placement.clone())];
        ctx.VSSetConstantBuffers(0, Some(&constants));
        ctx.PSSetConstantBuffers(0, Some(&constants));
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        ctx.Map(&uniforms, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut mapped))?;
        // Uniforms is a repr(C) block of numbers and arrays only.
        let mut data: Uniforms = std::mem::zeroed();
        data.view_size = [SIDE as f32; 2];
        data.light = [1.0; 4];
        mapped.pData.cast::<Uniforms>().write(data);
        ctx.Unmap(&uniforms, 0);

        let mut render = |shader: &ID3D11PixelShader, span, ground| -> Result<Vec<u8>> {
            ctx.Map(&placement, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut mapped))?;
            mapped.pData.cast::<Placement>().write(Placement {
                anchor: [SIDE as f32 * 0.5, 0.0],
                size: [SIDE as f32; 2],
                angle: 0.0,
                ground,
                padding: span,
            });
            ctx.Unmap(&placement, 0);
            ctx.ClearRenderTargetView(&view, &[0.0; 4]);
            ctx.PSSetShader(shader, None);
            ctx.Draw(4, 0);
            ctx.CopyResource(&readback, &target);
            ctx.Map(&readback, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
            let mut row = vec![0; SIDE as usize * 4];
            let mid = mapped.pData.cast::<u8>().add((mapped.RowPitch * SIDE / 2) as usize);
            std::ptr::copy_nonoverlapping(mid, row.as_mut_ptr(), row.len());
            ctx.Unmap(&readback, 0);
            Ok(row)
        };
        for angle in [0.0, -7.0, 12.5] {
            let row = render(&ball, [angle, 0.0], 0.5)?;
            let diameter = row.chunks_exact(4).filter(|pixel| pixel[3] > 128).count();
            assert!((60..=83).contains(&diameter), "diameter {diameter} at {angle} radians");
        }
        let frost = render(&halo, [0.8, 0.8], 107.0)?;
        let blossom = render(&halo, [0.8, 0.8], 407.0)?;
        assert_ne!(frost, blossom);
        for row in [frost, blossom] {
            assert_eq!(row[3], 0);
            assert!(row[48 * 4 + 3] > 30);
            assert_eq!(row[95 * 4 + 3], 0);
        }
        Ok(())
    }
}
