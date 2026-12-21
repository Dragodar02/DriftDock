use super::{MascotKind, SpriteDraw, props::Prop};
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, Default)]
pub struct View {
    pub size: [f32; 2],
    pub side: i8,
    pub hour: u32,
    pub rain: bool,
    pub dock: bool,
    pub particle: Option<(f32, f32)>,
    pub ceiling: f32,
    pub monitor: [i32; 4],
    pub window_edge: f32,
}
impl View {
    pub fn position(&self, (x, y): (f32, f32)) -> (f32, f32) {
        match self.side {
            -1 => (y, x),
            1 => (self.size[0] - y, x),
            _ => (x, y),
        }
    }
    pub fn local(&self, (x, y): (f32, f32)) -> (f32, f32) {
        match self.side {
            -1 => (y, x),
            1 => (y, self.size[0] - x),
            _ => (x, y),
        }
    }
    pub fn fit(&self, s: &mut SpriteDraw) {
        if self.size[0] <= 0. || self.size[1] <= 0. {
            return;
        }
        let (x, y) = self.position((s.x, s.y));
        let (a, b) = s.angle.sin_cos();
        let w = (s.width * b.abs() + s.height * a.abs()) * 0.5;
        let h = (s.height * b.abs() + s.width * a.abs()) * 0.5;
        let scale = (self.size[0] / (2. * w)).min(self.size[1] / (2. * h)).min(1.);
        s.width *= scale;
        s.height *= scale;
        let dx = (w * scale).min(self.size[0] * 0.5);
        let dy = (h * scale).min(self.size[1] * 0.5);
        s.x = x.clamp(dx, self.size[0] - dx);
        s.y = (y + s.height * 0.5).clamp(dy, self.size[1] - dy) - s.height * 0.5;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Layer {
    pub sprite: SpriteDraw,
    pub alpha: f32,
    pub actor: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Layers {
    pub items: [Option<Layer>; 16],
    len: usize,
    pub effect: Option<[f32; 7]>,
    pub tint_mix: f32,
    pub reveal: f32,
}
impl Layers {
    pub fn push(&mut self, layer: Layer) {
        if layer.alpha > 0.001
            && let Some(slot) = self.items.get_mut(self.len)
        {
            *slot = Some(layer);
            self.len += 1;
        }
    }
}
pub fn phase(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0., 1.)
}
pub fn ease(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}
pub fn arc(t: f32) -> f32 {
    4. * t * (1. - t)
}
pub fn mix(x: f32, y: f32, t: f32) -> f32 {
    x + (y - x) * t
}
pub fn beat(t: f32, n: f32) -> f32 {
    (t * n * PI * 2.).sin()
}

pub struct Scene {
    pub view: View,
    pub t: f32,
    pub x: f32,
    pub y: f32,
    pub left: f32,
    pub right: f32,
    pub scale: f32,
    pub target: (f32, f32),
    pub particle: Option<(f32, f32)>,
    pub body: SpriteDraw,
    pub alpha: f32,
    pub back: Layers,
    pub front: Layers,
    pub uk: bool,
    pub tint: u32,
}
impl Scene {
    pub fn edge(&self) -> f32 {
        if self.x - self.left < self.right - self.x { self.left } else { self.right }
    }
    pub fn far(&self) -> f32 {
        self.left + self.right - self.edge()
    }
    pub fn run(&mut self, x: f32) {
        self.body.x = x;
        self.body.flip_x = x < self.x;
        self.body.frame = (self.t * 36.) as u32 % 4;
    }
    pub fn jump(&mut self, t: f32, h: f32) {
        self.body.y += self.scale * h * arc(t);
        self.body.frame = if t < 0.5 { 4 } else { 5 };
    }
    pub fn prop(&mut self, p: Prop, x: f32, y: f32, w: f32, h: f32) {
        self.layer(p, x, y, w, h, 0., 1., true)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn layer(&mut self, p: Prop, x: f32, y: f32, w: f32, h: f32, angle: f32, alpha: f32, front: bool) {
        if w < 0.1 || h < 0.1 {
            return;
        }
        let sprite = SpriteDraw { x, y, width: w * self.scale, height: h * self.scale, frame: p as u32, angle, flip_x: false };
        let l = Layer { sprite, alpha: alpha.clamp(0., 1.), actor: false };
        if front { self.front.push(l) } else { self.back.push(l) }
    }
    pub fn burst(&mut self, p: Prop, x: f32, y: f32, t: f32, r: f32) {
        if !(0.0..1.).contains(&t) {
            return;
        }
        for i in 0..6 {
            let dx = (i as f32 - 2.5) * 0.4;
            let size = 7. + (i % 3) as f32 * 2.;
            let dy = arc(t) * (1. - dx.abs() * 0.55) - t * t * 0.28;
            self.layer(p, x + dx * r * self.scale * t, y + dy * r * self.scale, size, size, dx * t * 4., 1. - t * t, true);
        }
    }
    pub fn finish(mut self, kind: MascotKind) -> (Option<(MascotKind, SpriteDraw)>, Layers) {
        self.back.push(Layer { sprite: self.body, alpha: self.alpha, actor: true });
        for l in self.front.items.into_iter().flatten() {
            self.back.push(l);
        }
        for l in self.back.items.iter_mut().flatten() {
            self.view.fit(&mut l.sprite);
        }
        self.view.fit(&mut self.body);
        ((self.alpha > 0.).then_some((kind, self.body)), self.back)
    }
}
