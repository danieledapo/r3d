/// Lightweight 2D uniform spatial hash grid for fast minimum-distance queries
/// during stroke placement.
#[derive(Debug, Clone)]
pub struct SpatialGrid2D {
    cell_size: f64,
    inv_cell_size: f64,
    cols: usize,
    rows: usize,
    cells: Vec<Vec<[f64; 2]>>,
}

impl SpatialGrid2D {
    /// Create a grid covering `[0, width) × [0, height)` with the given cell size.
    pub fn new(width: f64, height: f64, cell_size: f64) -> Self {
        let cell_size = cell_size.max(1.0);
        let inv_cell_size = 1.0 / cell_size;
        let cols = (width * inv_cell_size).ceil().max(1.0) as usize;
        let rows = (height * inv_cell_size).ceil().max(1.0) as usize;
        Self {
            cell_size,
            inv_cell_size,
            cols,
            rows,
            cells: vec![Vec::new(); cols * rows],
        }
    }

    /// Insert a 2D point into the grid. Out-of-bounds coordinates are clamped
    /// to the nearest border cell.
    pub fn insert(&mut self, p: [f64; 2]) {
        let (cx, cy) = self.cell_coords(p[0], p[1]);
        self.cells[cy * self.cols + cx].push(p);
    }

    /// Insert all points from a slice into the grid.
    pub fn insert_slice(&mut self, points: &[[f64; 2]]) {
        for &p in points {
            self.insert(p);
        }
    }

    /// Returns `true` if any stored point lies strictly closer than `radius`
    /// to `p`.
    pub fn has_point_within(&self, p: [f64; 2], radius: f64) -> bool {
        if radius <= 0.0 {
            return false;
        }
        let r2 = radius * radius;
        let range = (radius * self.inv_cell_size).ceil() as isize;
        let (cx, cy) = self.cell_coords(p[0], p[1]);
        let cx = cx as isize;
        let cy = cy as isize;

        let x0 = (cx - range).max(0) as usize;
        let x1 = (cx + range).min(self.cols as isize - 1) as usize;
        let y0 = (cy - range).max(0) as usize;
        let y1 = (cy + range).min(self.rows as isize - 1) as usize;

        for gy in y0..=y1 {
            let row_offset = gy * self.cols;
            for gx in x0..=x1 {
                for q in &self.cells[row_offset + gx] {
                    let dx = p[0] - q[0];
                    let dy = p[1] - q[1];
                    if dx * dx + dy * dy < r2 {
                        return true;
                    }
                }
            }
        }

        false
    }

    pub fn cell_size(&self) -> f64 {
        self.cell_size
    }

    fn cell_coords(&self, x: f64, y: f64) -> (usize, usize) {
        let cx = (x * self.inv_cell_size)
            .floor()
            .clamp(0.0, (self.cols - 1) as f64) as usize;
        let cy = (y * self.inv_cell_size)
            .floor()
            .clamp(0.0, (self.rows - 1) as f64) as usize;
        (cx, cy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_points_across_cell_boundaries() {
        let mut grid = SpatialGrid2D::new(100.0, 100.0, 4.0);
        grid.insert([10.0, 10.0]);

        assert!(grid.has_point_within([11.5, 10.0], 2.0));
        assert!(grid.has_point_within([19.0, 10.0], 10.0));
        assert!(!grid.has_point_within([21.0, 10.0], 10.0));
    }

    #[test]
    fn empty_grid_never_collides() {
        let grid = SpatialGrid2D::new(50.0, 50.0, 5.0);
        assert!(!grid.has_point_within([25.0, 25.0], 20.0));
    }
}
