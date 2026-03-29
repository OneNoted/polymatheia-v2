use serde::{Deserialize, Serialize};

pub type StateVec = Vec<f64>;
pub const MAX_RENDER_POINTS: usize = 1_000_000;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TimePoint {
    pub t: f64,
    pub state: StateVec,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Trajectory {
    pub points: Vec<TimePoint>,
    pub dim: usize,
    /// Which state dimensions map to x/y/z in the 3D view
    pub axes: [usize; 3],
}

impl Trajectory {
    pub fn new(dim: usize, axes: [usize; 3]) -> Self {
        Self {
            points: Vec::new(),
            dim,
            axes,
        }
    }

    pub fn render_start_index(&self, tail_time: f64) -> usize {
        if self.points.is_empty() || tail_time <= 0.0 {
            return 0;
        }

        let end_t = self.points.last().map(|point| point.t).unwrap_or(0.0);
        let start_t = end_t - tail_time;
        self.points
            .iter()
            .position(|point| point.t >= start_t)
            .unwrap_or(self.points.len().saturating_sub(1))
    }

    pub fn rendered_duration(&self, tail_time: f64) -> f64 {
        if self.points.is_empty() {
            return 0.0;
        }

        let start_index = self.render_start_index(tail_time);
        let start_t = self.points[start_index].t;
        let end_t = self.points.last().map(|point| point.t).unwrap_or(start_t);
        (end_t - start_t).max(0.0)
    }

    pub fn pack_for_render(&self, max_points: usize, tail_time: f64) -> PackedTrajectory {
        let requested_points = max_points.max(2);
        if self.points.is_empty() {
            return PackedTrajectory {
                positions: Vec::new(),
                lifetimes: Vec::new(),
                point_count: 0,
                bounds: TrajectoryBounds::default(),
                axes: self.axes,
            };
        }

        let start_index = self.render_start_index(tail_time);
        let visible_points = &self.points[start_index..];
        let stride = visible_points
            .len()
            .saturating_sub(1)
            .div_ceil(requested_points.saturating_sub(1))
            .max(1);
        let mut sample_indices = (start_index..self.points.len())
            .step_by(stride)
            .collect::<Vec<_>>();
        let last_index = self.points.len().saturating_sub(1);
        if sample_indices.last().copied() != Some(last_index) {
            sample_indices.push(last_index);
        }

        let sampled = sample_indices
            .iter()
            .map(|&index| {
                let point = &self.points[index];
                [
                    point.state.get(self.axes[0]).copied().unwrap_or(0.0) as f32,
                    point.state.get(self.axes[1]).copied().unwrap_or(0.0) as f32,
                    point.state.get(self.axes[2]).copied().unwrap_or(0.0) as f32,
                ]
            })
            .collect::<Vec<_>>();

        let bounds = TrajectoryBounds::from_points(&sampled);
        let world_scale = 34.0 / bounds.span.max(1e-5);
        let start_t = visible_points.first().map(|point| point.t).unwrap_or(0.0);
        let end_t = visible_points
            .last()
            .map(|point| point.t)
            .unwrap_or(start_t);
        let visible_duration = (end_t - start_t).max(0.0);
        let positions = sampled
            .iter()
            .flat_map(|point| {
                [
                    (point[0] - bounds.center[0]) * world_scale,
                    (point[1] - bounds.center[1]) * world_scale,
                    (point[2] - bounds.center[2]) * world_scale,
                ]
            })
            .collect::<Vec<_>>();
        let lifetimes = sample_indices
            .iter()
            .map(|&index| {
                let t = self.points[index].t;
                if visible_duration <= 1e-9 {
                    1.0
                } else {
                    ((t - start_t) / visible_duration).clamp(0.0, 1.0) as f32
                }
            })
            .collect::<Vec<_>>();

        PackedTrajectory {
            point_count: sampled.len(),
            positions,
            lifetimes,
            bounds,
            axes: self.axes,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct TrajectoryBounds {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub center: [f32; 3],
    pub span: f32,
}

impl TrajectoryBounds {
    fn from_points(points: &[[f32; 3]]) -> Self {
        if points.is_empty() {
            return Self::default();
        }

        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for point in points {
            for axis in 0..3 {
                min[axis] = min[axis].min(point[axis]);
                max[axis] = max[axis].max(point[axis]);
            }
        }

        let center = [
            (min[0] + max[0]) * 0.5,
            (min[1] + max[1]) * 0.5,
            (min[2] + max[2]) * 0.5,
        ];
        let span = (max[0] - min[0]).max(max[1] - min[1]).max(max[2] - min[2]);

        Self {
            min,
            max,
            center,
            span,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PackedTrajectory {
    pub positions: Vec<f32>,
    pub lifetimes: Vec<f32>,
    pub point_count: usize,
    pub bounds: TrajectoryBounds,
    pub axes: [usize; 3],
}

#[cfg(test)]
mod tests {
    use super::{TimePoint, Trajectory};

    #[test]
    fn pack_for_render_flattens_and_centers_points() {
        let trajectory = Trajectory {
            dim: 3,
            axes: [0, 1, 2],
            points: vec![
                TimePoint {
                    t: 0.0,
                    state: vec![0.0, 0.0, 0.0],
                },
                TimePoint {
                    t: 1.0,
                    state: vec![2.0, 4.0, 6.0],
                },
                TimePoint {
                    t: 2.0,
                    state: vec![4.0, 8.0, 12.0],
                },
            ],
        };

        let packed = trajectory.pack_for_render(10, 0.0);

        assert_eq!(packed.point_count, 3);
        assert_eq!(packed.positions.len(), 9);
        assert_eq!(packed.lifetimes.len(), 3);
        assert_eq!(packed.lifetimes, vec![0.0, 0.5, 1.0]);
        assert_eq!(packed.bounds.center, [2.0, 4.0, 6.0]);
        assert!(packed.positions.iter().all(|value| value.is_finite()));
    }

    #[test]
    fn pack_for_render_downsamples_large_trajectories() {
        let trajectory = Trajectory {
            dim: 3,
            axes: [0, 1, 2],
            points: (0..100)
                .map(|index| TimePoint {
                    t: index as f64,
                    state: vec![index as f64, 0.0, 0.0],
                })
                .collect(),
        };

        let packed = trajectory.pack_for_render(10, 0.0);

        assert!(packed.point_count <= 10);
        assert_eq!(packed.positions.len(), packed.point_count * 3);
        assert_eq!(packed.lifetimes.len(), packed.point_count);
        assert_eq!(packed.lifetimes.first().copied(), Some(0.0));
        assert_eq!(packed.lifetimes.last().copied(), Some(1.0));
    }

    #[test]
    fn pack_for_render_tail_window_uses_recent_points() {
        let trajectory = Trajectory {
            dim: 3,
            axes: [0, 1, 2],
            points: (0..20)
                .map(|index| TimePoint {
                    t: index as f64,
                    state: vec![index as f64, 0.0, 0.0],
                })
                .collect(),
        };

        let packed = trajectory.pack_for_render(100, 5.0);

        assert!(packed.point_count <= 6);
        assert_eq!(packed.lifetimes.first().copied(), Some(0.0));
        assert_eq!(packed.lifetimes.last().copied(), Some(1.0));
        assert!(trajectory.rendered_duration(5.0) <= 5.0 + 1e-6);
    }
}
