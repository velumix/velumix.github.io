//! Real-time Aquatica Boids / Flocking Simulation running natively on GPUI's GPU canvas.
//! Inspired directly by Velumix's Aquatica Observatory fish schooling system.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlockPreset {
    CoralReef,
    OpenSeaVortex,
    Baitball,
    PredatorScatter,
}

impl FlockPreset {
    pub const ALL: &'static [Self] = &[
        Self::CoralReef,
        Self::OpenSeaVortex,
        Self::Baitball,
        Self::PredatorScatter,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::CoralReef => "reef",
            Self::OpenSeaVortex => "vortex",
            Self::Baitball => "baitball",
            Self::PredatorScatter => "scatter",
        }
    }

    pub fn from_id(s: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|p| p.id() == s)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::CoralReef => "Coral Reef",
            Self::OpenSeaVortex => "Open Sea Vortex",
            Self::Baitball => "Tight Baitball",
            Self::PredatorScatter => "Predator Scatter",
        }
    }

    pub fn params(self) -> FlockParams {
        match self {
            Self::CoralReef => FlockParams {
                separation: 1.35,
                alignment: 1.15,
                cohesion: 0.95,
                max_speed: 0.28,
                vortex_pull: 0.12,
                scatter_center: false,
            },
            Self::OpenSeaVortex => FlockParams {
                separation: 1.10,
                alignment: 1.45,
                cohesion: 0.80,
                max_speed: 0.34,
                vortex_pull: 0.55,
                scatter_center: false,
            },
            Self::Baitball => FlockParams {
                separation: 0.90,
                alignment: 1.30,
                cohesion: 1.75,
                max_speed: 0.30,
                vortex_pull: 0.30,
                scatter_center: false,
            },
            Self::PredatorScatter => FlockParams {
                separation: 1.80,
                alignment: 0.85,
                cohesion: 0.65,
                max_speed: 0.42,
                vortex_pull: 0.05,
                scatter_center: true,
            },
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct FlockParams {
    pub separation: f32,
    pub alignment: f32,
    pub cohesion: f32,
    pub max_speed: f32,
    pub vortex_pull: f32,
    pub scatter_center: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Boid {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub accent_group: u8,
}

pub struct BoidSim {
    pub boids: Vec<Boid>,
    pub params: FlockParams,
    pub preset: FlockPreset,
    pub ticks: u64,
}

impl BoidSim {
    pub fn new(preset: FlockPreset) -> Self {
        let mut sim = Self {
            boids: Vec::with_capacity(44),
            params: preset.params(),
            preset,
            ticks: 0,
        };
        sim.reset(preset);
        sim
    }

    pub fn reset(&mut self, preset: FlockPreset) {
        self.preset = preset;
        self.params = preset.params();
        self.ticks = 0;
        self.boids.clear();

        let count = 44usize;
        for i in 0..count {
            let angle = (i as f32) * 2.399_963_2; // golden angle spiral
            let radius = 0.10 + 0.32 * ((i as f32 + 0.5) / count as f32).sqrt();
            let x = 0.5 + angle.cos() * radius;
            let y = 0.5 + angle.sin() * radius * 0.72;
            let heading = angle + 1.57;
            let speed = self.params.max_speed * 0.65;
            self.boids.push(Boid {
                x,
                y,
                vx: heading.cos() * speed,
                vy: heading.sin() * speed,
                accent_group: (i % 3) as u8,
            });
        }
    }

    pub fn step(&mut self, dt: f32) {
        let n = self.boids.len();
        if n == 0 {
            return;
        }
        let neighbor_r = 0.135f32;
        let sep_r = 0.055f32;
        let snapshot = self.boids.clone();
        let p = self.params;

        for (i, boid) in self.boids.iter_mut().enumerate() {
            let (mut sep_x, mut sep_y) = (0.0f32, 0.0f32);
            let (mut ali_x, mut ali_y) = (0.0f32, 0.0f32);
            let (mut coh_x, mut coh_y) = (0.0f32, 0.0f32);
            let mut count = 0u32;

            for (j, other) in snapshot.iter().enumerate() {
                if i == j {
                    continue;
                }
                let dx = other.x - boid.x;
                let dy = other.y - boid.y;
                let dist_sq = dx * dx + dy * dy;
                if dist_sq > 1e-6 && dist_sq < neighbor_r * neighbor_r {
                    let dist = dist_sq.sqrt();
                    ali_x += other.vx;
                    ali_y += other.vy;
                    coh_x += other.x;
                    coh_y += other.y;
                    count += 1;

                    if dist < sep_r {
                        let weight = (sep_r - dist) / sep_r;
                        sep_x -= (dx / dist) * weight;
                        sep_y -= (dy / dist) * weight;
                    }
                }
            }

            let (mut ax, mut ay) = (sep_x * p.separation * 1.4, sep_y * p.separation * 1.4);

            if count > 0 {
                let inv = 1.0 / count as f32;
                ax += (ali_x * inv - boid.vx) * p.alignment * 1.6;
                ay += (ali_y * inv - boid.vy) * p.alignment * 1.6;
                ax += (coh_x * inv - boid.x) * p.cohesion * 2.2;
                ay += (coh_y * inv - boid.y) * p.cohesion * 2.2;
            }

            // Gentle reef vortex or predator avoidance around center (0.5, 0.5)
            let cx = boid.x - 0.5;
            let cy = boid.y - 0.5;
            let cdist = (cx * cx + cy * cy).sqrt().max(0.01);
            if p.scatter_center && cdist < 0.24 {
                let push = (0.24 - cdist) / 0.24;
                ax += (cx / cdist) * push * 2.4;
                ay += (cy / cdist) * push * 2.4;
            } else if p.vortex_pull > 0.0 {
                // Tangential swirl + slight inward pull
                ax += (-cy / cdist) * p.vortex_pull * 0.7 - cx * p.vortex_pull * 0.4;
                ay += (cx / cdist) * p.vortex_pull * 0.7 - cy * p.vortex_pull * 0.4;
            }

            // Soft aquarium wall containment
            let margin = 0.085;
            if boid.x < margin {
                ax += (margin - boid.x) * 8.5;
            } else if boid.x > 1.0 - margin {
                ax -= (boid.x - (1.0 - margin)) * 8.5;
            }
            if boid.y < margin {
                ay += (margin - boid.y) * 8.5;
            } else if boid.y > 1.0 - margin {
                ay -= (boid.y - (1.0 - margin)) * 8.5;
            }

            boid.vx += ax * dt;
            boid.vy += ay * dt;

            let speed = (boid.vx * boid.vx + boid.vy * boid.vy).sqrt().max(1e-4);
            let min_speed = p.max_speed * 0.42;
            let clamped = speed.clamp(min_speed, p.max_speed);
            boid.vx = (boid.vx / speed) * clamped;
            boid.vy = (boid.vy / speed) * clamped;

            boid.x = (boid.x + boid.vx * dt).clamp(0.03, 0.97);
            boid.y = (boid.y + boid.vy * dt).clamp(0.04, 0.96);
        }

        self.ticks = self.ticks.wrapping_add(1);
    }

    pub fn avg_speed(&self) -> f32 {
        if self.boids.is_empty() {
            return 0.0;
        }
        let total: f32 = self
            .boids
            .iter()
            .map(|b| (b.vx * b.vx + b.vy * b.vy).sqrt())
            .sum();
        total / self.boids.len() as f32
    }

    pub fn luau_export(&self) -> String {
        format!(
            "-- Generated by Aquatica Boids Lab (GPUI)\nreturn {{\n    preset = {:?},\n    fishCount = {},\n    separation = {:.2},\n    alignment = {:.2},\n    cohesion = {:.2},\n    maxSpeed = {:.2},\n    vortexPull = {:.2},\n    predatorScatter = {},\n}}",
            self.preset.label(),
            self.boids.len(),
            self.params.separation,
            self.params.alignment,
            self.params.cohesion,
            self.params.max_speed,
            self.params.vortex_pull,
            self.params.scatter_center,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{BoidSim, FlockPreset};

    #[test]
    fn boids_stay_bounded_and_export_luau() {
        let mut sim = BoidSim::new(FlockPreset::OpenSeaVortex);
        for _ in 0..60 {
            sim.step(0.033);
        }
        assert!(sim.boids.iter().all(|b| b.x >= 0.0 && b.x <= 1.0 && b.y >= 0.0 && b.y <= 1.0));
        assert!(sim.luau_export().contains("Open Sea Vortex"));
    }
}
