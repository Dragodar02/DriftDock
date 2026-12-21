//! Isolated acceptance run for a covered desktop. No HWND, swap chain, wallpaper or desktop sampling.
use super::*;
use crate::{
    santa::{DockZone, SantaInput},
    seasonal_mascot::{Layers, SeasonalMascot, View, planner::skills},
};
pub(super) fn draw_layers(gpu: &Gpu, kind: MascotKind, layers: Layers) -> Result<()> {
    let context = &gpu.context;
    unsafe {
        if let Some([style, clock, x, y, floor, k, opacity]) = layers.effect {
            context.PSSetShader(&gpu.season_fx, None);
            for (w, h, cy, mode, alpha) in [
                (69., 13., floor, -1., opacity.abs() * (1. - (y - floor).abs() / (88. * k)).clamp(0., 1.)),
                (114., 114., y + 28. * k, style, opacity),
            ] {
                if alpha <= 0.01 {
                    continue;
                }
                let placement =
                    Placement { anchor: [x, cy - h * k * 0.5], size: [w * k, h * k], angle: 0., ground: mode, padding: [clock, alpha] };
                gpu.write(&gpu.placement, &placement)?;
                context.Draw(4, 0);
            }
            context.PSSetShader(&gpu.santa_fragment, None);
        }
        for layer in layers.items.into_iter().flatten() {
            let s = layer.sprite;
            let atlas = if !layer.actor {
                &gpu.prop_atlas
            } else {
                match kind {
                    MascotKind::Fox => &gpu.fox_atlas,
                    MascotKind::Cat => &gpu.cat_atlas,
                    MascotKind::Penguin => &gpu.penguin_atlas,
                    MascotKind::Hedgehog => &gpu.hedgehog_atlas,
                    MascotKind::Bee => &gpu.bee_atlas,
                    MascotKind::Chameleon => &gpu.chameleon_atlas,
                    MascotKind::Ghost => &gpu.ghost_atlas,
                    MascotKind::Frog => &gpu.frog_atlas,
                    _ => &gpu.santa_atlas,
                }
            };
            let count = if layer.actor && layers.effect.is_some() {
                132
            } else if layer.actor {
                seasonal_mascot::SEASONAL_FRAME_COUNT
            } else {
                seasonal_mascot::props::COUNT
            } as f32;
            let u0 = s.frame as f32 / count;
            let u1 = (s.frame + 1) as f32 / count;
            let span = if s.flip_x { [u1, u0] } else { [u0, u1] };
            let tint = layer.actor && s.frame < 122 && (layers.tint_mix >= 10. || layers.reveal < 1.);
            if tint {
                context.PSSetShader(&gpu.season_fx, None);
            }
            let placement = Placement {
                anchor: [s.x, s.y],
                size: [s.width, s.height],
                angle: s.angle,
                ground: if tint && layers.reveal < 1. {
                    20. + layers.reveal
                } else if tint {
                    layers.tint_mix
                } else {
                    1. - layer.alpha
                },
                padding: span,
            };
            gpu.write(&gpu.placement, &placement)?;
            context.PSSetShaderResources(1, Some(&[Some(atlas.clone())]));
            context.Draw(4, 0);
            if tint {
                context.PSSetShader(&gpu.santa_fragment, None);
            }
        }
    }
    Ok(())
}

pub fn run() -> Result<()> {
    let gpu = Gpu::new()?;
    let ctx = &gpu.context;
    let device = &gpu.device;
    let root = std::env::temp_dir().join(format!("DriftDock-frame-test-{}", std::process::id()));
    std::fs::create_dir(&root).map_err(|_| Error::empty())?;
    unsafe {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: 800,
            Height: 480,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
            ..Default::default()
        };
        let (mut target, mut view, mut read) = (None, None, None);
        device.CreateTexture2D(&desc, None, Some(&mut target))?;
        let target = target.ok_or_else(Error::empty)?;
        device.CreateRenderTargetView(&target, None, Some(&mut view))?;
        let view = view.ok_or_else(Error::empty)?;
        device.CreateTexture2D(
            &D3D11_TEXTURE2D_DESC { Usage: D3D11_USAGE_STAGING, BindFlags: 0, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, ..desc },
            None,
            Some(&mut read),
        )?;
        let read = read.ok_or_else(Error::empty)?;
        ctx.OMSetRenderTargets(Some(&[Some(view.clone())]), None);
        ctx.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: 800., Height: 480., MaxDepth: 1., ..Default::default() }]));
        ctx.RSSetState(&gpu.raster);
        ctx.OMSetBlendState(&gpu.blend, None, u32::MAX);
        ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
        let constants = [Some(gpu.uniforms.clone()), Some(gpu.placement.clone())];
        ctx.VSSetConstantBuffers(0, Some(&constants));
        ctx.PSSetConstantBuffers(0, Some(&constants));
        ctx.VSSetShader(&gpu.santa_vertex, None);
        ctx.PSSetShader(&gpu.santa_fragment, None);
        ctx.PSSetSamplers(0, Some(&[Some(gpu.point_sampler.clone())]));
        let mut data: Uniforms = std::mem::zeroed();
        data.view_size = [800., 480.];
        data.light = [1.; 4];
        data.scale = 1.;
        gpu.write(&gpu.uniforms, &data)?;
        if std::env::args().any(|a| a == "--profile-scenes") {
            use std::time::{Duration, Instant};
            let mut m = SeasonalMascot::new(73);
            m.view = View { size: data.view_size, ceiling: 480., dock: true, rain: true, window_edge: 132., ..Default::default() };
            let start = Instant::now();
            let ready = root.join("active");
            std::fs::write(&ready, b"60").map_err(|_| Error::empty())?;
            let mut frames = 0;
            for &kind in &[
                MascotKind::Fox,
                MascotKind::Frog,
                MascotKind::Cat,
                MascotKind::Penguin,
                MascotKind::Bee,
                MascotKind::Hedgehog,
                MascotKind::Chameleon,
                MascotKind::Ghost,
            ] {
                m.force = Some(5);
                for _ in 0..300 {
                    let out = m.step(
                        kind,
                        1. / 60.,
                        Some(DockZone { left: 100., right: 700., top: 68. }),
                        [0.; 4],
                        Some((550., 170.)),
                        true,
                        SantaInput::default(),
                    );
                    ctx.ClearRenderTargetView(&view, &[0.; 4]);
                    draw_layers(&gpu, kind, out.layers)?;
                    ctx.Flush();
                    frames += 1;
                    std::thread::sleep(Duration::from_secs_f64(frames as f64 / 60.).saturating_sub(start.elapsed()));
                }
            }
            return Ok(());
        }
        let mut pixels = vec![0u8; 800 * 480 * 4];
        for &kind in driftdock_ipc::CHARACTERS.iter().filter(|&&k| k != MascotKind::Santa) {
            let dir = root.join(format!("{kind:?}"));
            std::fs::create_dir(&dir).map_err(|_| Error::empty())?;
            for (i, spec) in skills(kind).iter().enumerate() {
                let mut m = SeasonalMascot::new(73);
                m.view = View { size: data.view_size, ceiling: 480., dock: true, rain: true, window_edge: 132., ..Default::default() };
                m.force = Some(i);
                let mut layers = Layers::default();
                for _ in 0..(spec.min * 30.) as usize {
                    layers = m
                        .step(
                            kind,
                            1. / 60.,
                            Some(DockZone { left: 100., right: 700., top: 68. }),
                            [0.; 4],
                            Some((550., 170.)),
                            true,
                            SantaInput::default(),
                        )
                        .layers;
                }
                ctx.ClearRenderTargetView(&view, &[0.; 4]);
                draw_layers(&gpu, kind, layers)?;
                ctx.CopyResource(&read, &target);
                let mut map = D3D11_MAPPED_SUBRESOURCE::default();
                ctx.Map(&read, 0, D3D11_MAP_READ, 0, Some(&mut map))?;
                for (y, row) in pixels.as_chunks_mut::<3200>().0.iter_mut().enumerate() {
                    std::ptr::copy_nonoverlapping(map.pData.cast::<u8>().add(y * map.RowPitch as usize), row.as_mut_ptr(), 3200);
                }
                ctx.Unmap(&read, 0);
                if pixels.iter().all(|v| *v == 0) {
                    return Err(Error::empty());
                }
                std::fs::write(dir.join(format!("skill-{i:02}-1-800x480.bgra")), &pixels).map_err(|_| Error::empty())?;
            }
        }
    }
    Ok(())
}
