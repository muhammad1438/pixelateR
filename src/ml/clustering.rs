use anyhow::Result;
use ndarray::{s, Array1, Array2, Axis};
use rand::prelude::*;
use rayon::prelude::*;

#[derive(Debug, Clone)]
pub struct KMeans {
    k: usize,
    max_iter: usize,
    tol: f64,
    centroids: Option<Array2<f64>>,
}

impl KMeans {
    pub fn new(k: usize) -> Self {
        Self {
            k,
            max_iter: 100,
            tol: 1e-4,
            centroids: None,
        }
    }

    pub fn with_max_iter(mut self, max_iter: usize) -> Self {
        self.max_iter = max_iter;
        self
    }

    pub fn with_tolerance(mut self, tol: f64) -> Self {
        self.tol = tol;
        self
    }

    /// Fit KMeans to RGB data, applying SCALE_RGB pre-shift and quantization snapping
    pub fn fit(&mut self, data: &Array2<f64>) -> Result<()> {
        let (n_samples, n_features) = data.dim();

        if n_samples == 0 {
            return Err(anyhow::anyhow!("Cannot fit KMeans on empty data"));
        }

        if self.k > n_samples {
            return Err(anyhow::anyhow!(
                "k ({}) cannot be larger than number of samples ({})",
                self.k,
                n_samples
            ));
        }

        // Apply SCALE_RGB pre-shift (similar to Python pyxelate)
        let mut scaled_data = data.clone();
        self.apply_scale_rgb(&mut scaled_data);

        // Initialize centroids randomly
        let mut centroids = self.initialize_centroids(&scaled_data)?;
        let mut labels = Array1::<usize>::zeros(n_samples);

        for _iteration in 0..self.max_iter {
            let old_centroids = centroids.clone();

            // Assign each point to nearest centroid (parallelized)
            labels
                .axis_iter_mut(Axis(0))
                .into_par_iter()
                .zip(scaled_data.axis_iter(Axis(0)))
                .for_each(|(mut label, point)| {
                    let mut min_dist = f64::INFINITY;
                    let mut best_cluster = 0;

                    for j in 0..self.k {
                        let centroid = centroids.slice(s![j, ..]);
                        let dist = self.euclidean_distance(&point, &centroid);
                        if dist < min_dist {
                            min_dist = dist;
                            best_cluster = j;
                        }
                    }
                    label[[]] = best_cluster;
                });

            // Update centroids
            for j in 0..self.k {
                let cluster_points: Vec<usize> = labels
                    .iter()
                    .enumerate()
                    .filter(|(_, &label)| label == j)
                    .map(|(i, _)| i)
                    .collect();

                if !cluster_points.is_empty() {
                    for feature in 0..n_features {
                        let sum: f64 = cluster_points
                            .iter()
                            .map(|&i| scaled_data[[i, feature]])
                            .sum();
                        centroids[[j, feature]] = sum / cluster_points.len() as f64;
                    }
                }
            }

            // Check for convergence
            let centroid_shift = self.max_centroid_shift(&old_centroids, &centroids);
            if centroid_shift < self.tol {
                break;
            }
        }

        // Apply quantization snapping to final centroids
        self.apply_quantization_snapping(&mut centroids);

        self.centroids = Some(centroids);
        Ok(())
    }

    /// Predict cluster labels for new data
    pub fn predict(&self, data: &Array2<f64>) -> Result<Array1<usize>> {
        let centroids = self
            .centroids
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("KMeans not fitted yet"))?;

        let n_samples = data.nrows();
        let mut labels = Array1::<usize>::zeros(n_samples);

        // Parallelize prediction
        labels
            .axis_iter_mut(Axis(0))
            .into_par_iter()
            .zip(data.axis_iter(Axis(0)))
            .for_each(|(mut label, point)| {
                let mut min_dist = f64::INFINITY;
                let mut best_cluster = 0;

                for j in 0..self.k {
                    let centroid = centroids.slice(s![j, ..]);
                    let dist = self.euclidean_distance(&point, &centroid);
                    if dist < min_dist {
                        min_dist = dist;
                        best_cluster = j;
                    }
                }
                label[[]] = best_cluster;
            });

        Ok(labels)
    }

    /// Get the learned centroids as RGB palette
    pub fn get_palette(&self) -> Result<Vec<[u8; 3]>> {
        let centroids = self
            .centroids
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("KMeans not fitted yet"))?;

        let mut palette = Vec::with_capacity(self.k);

        for i in 0..self.k {
            let r = (centroids[[i, 0]].clamp(0.0, 1.0) * 255.0) as u8;
            let g = (centroids[[i, 1]].clamp(0.0, 1.0) * 255.0) as u8;
            let b = (centroids[[i, 2]].clamp(0.0, 1.0) * 255.0) as u8;
            palette.push([r, g, b]);
        }

        Ok(palette)
    }

    fn initialize_centroids(&self, data: &Array2<f64>) -> Result<Array2<f64>> {
        let (n_samples, n_features) = data.dim();
        let mut rng = thread_rng();

        // Use KMeans++ initialization for better initial centroids
        let mut centroids = Array2::<f64>::zeros((self.k, n_features));

        // Choose first centroid randomly
        let first_idx = rng.gen_range(0..n_samples);
        for j in 0..n_features {
            centroids[[0, j]] = data[[first_idx, j]];
        }

        // Choose remaining centroids using KMeans++ method
        for i in 1..self.k {
            let mut distances = Array1::<f64>::zeros(n_samples);

            // Calculate distance to nearest existing centroid for each point
            for point_idx in 0..n_samples {
                let mut min_dist = f64::INFINITY;
                for centroid_idx in 0..i {
                    let point = data.slice(s![point_idx, ..]);
                    let centroid = centroids.slice(s![centroid_idx, ..]);
                    let dist = self.euclidean_distance(&point, &centroid);
                    min_dist = min_dist.min(dist);
                }
                distances[point_idx] = min_dist * min_dist; // Square for probability weighting
            }

            // Choose next centroid with probability proportional to squared distance
            let total_distance: f64 = distances.sum();
            if total_distance > 0.0 {
                let target = rng.gen::<f64>() * total_distance;
                let mut cumsum = 0.0;
                let mut chosen_idx = 0;

                for (idx, &dist) in distances.iter().enumerate() {
                    cumsum += dist;
                    if cumsum >= target {
                        chosen_idx = idx;
                        break;
                    }
                }

                for j in 0..n_features {
                    centroids[[i, j]] = data[[chosen_idx, j]];
                }
            } else {
                // Fallback to random selection
                let random_idx = rng.gen_range(0..n_samples);
                for j in 0..n_features {
                    centroids[[i, j]] = data[[random_idx, j]];
                }
            }
        }

        Ok(centroids)
    }

    fn euclidean_distance(
        &self,
        a: &ndarray::ArrayView1<f64>,
        b: &ndarray::ArrayView1<f64>,
    ) -> f64 {
        a.iter()
            .zip(b.iter())
            .map(|(&x, &y)| (x - y).powi(2))
            .sum::<f64>()
            .sqrt()
    }

    fn max_centroid_shift(&self, old: &Array2<f64>, new: &Array2<f64>) -> f64 {
        let mut max_shift: f64 = 0.0;
        for i in 0..old.nrows() {
            let old_centroid = old.slice(s![i, ..]);
            let new_centroid = new.slice(s![i, ..]);
            let shift = self.euclidean_distance(&old_centroid, &new_centroid);
            max_shift = max_shift.max(shift);
        }
        max_shift
    }

    /// Apply SCALE_RGB pre-shift similar to Python pyxelate
    fn apply_scale_rgb(&self, data: &mut Array2<f64>) {
        // Python pyxelate applies a small shift to RGB values before clustering
        // This helps with numerical stability and clustering quality
        let shift = 0.01; // Small shift to avoid pure zeros

        for mut row in data.rows_mut() {
            for value in row.iter_mut() {
                *value = (*value + shift).min(1.0);
            }
        }
    }

    /// Apply quantization snapping to centroids to ensure clean RGB values
    fn apply_quantization_snapping(&self, centroids: &mut Array2<f64>) {
        // Snap centroids to clean values, similar to Python pyxelate
        for mut row in centroids.rows_mut() {
            for value in row.iter_mut() {
                // Round to nearest 1/255 increment for clean RGB conversion
                *value = (*value * 255.0).round() / 255.0;
                *value = value.clamp(0.0, 1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ndarray::array;

    #[test]
    fn kmeans_basic_clustering() {
        // Create simple 2D data with two obvious clusters
        let data = array![
            [0.1, 0.1, 0.1], // Cluster 1 (dark)
            [0.2, 0.2, 0.2],
            [0.15, 0.15, 0.15],
            [0.8, 0.8, 0.8], // Cluster 2 (bright)
            [0.9, 0.9, 0.9],
            [0.85, 0.85, 0.85]
        ];

        let mut kmeans = KMeans::new(2);
        kmeans.fit(&data).unwrap();

        let palette = kmeans.get_palette().unwrap();
        assert_eq!(palette.len(), 2);

        // Verify we get two distinct colors
        let color1 = palette[0];
        let color2 = palette[1];

        // Should be significantly different
        let diff = ((color1[0] as i32 - color2[0] as i32).abs()
            + (color1[1] as i32 - color2[1] as i32).abs()
            + (color1[2] as i32 - color2[2] as i32).abs()) as u32;
        assert!(
            diff > 100,
            "Colors too similar: {:?} vs {:?}",
            color1,
            color2
        );
    }

    #[test]
    fn kmeans_prediction() {
        let data = array![[0.0, 0.0, 0.0], [1.0, 1.0, 1.0]];

        let mut kmeans = KMeans::new(2);
        kmeans.fit(&data).unwrap();

        let test_data = array![[0.1, 0.1, 0.1], [0.9, 0.9, 0.9]];

        let labels = kmeans.predict(&test_data).unwrap();
        assert_eq!(labels.len(), 2);

        // Labels should be different (one near black, one near white)
        assert_ne!(labels[0], labels[1]);
    }

    #[test]
    fn kmeans_single_cluster() {
        let data = array![[0.5, 0.5, 0.5]];

        let mut kmeans = KMeans::new(1);
        kmeans.fit(&data).unwrap();

        let palette = kmeans.get_palette().unwrap();
        assert_eq!(palette.len(), 1);

        // Should be close to middle gray
        let color = palette[0];
        assert!((color[0] as i32 - 128).abs() < 50);
        assert!((color[1] as i32 - 128).abs() < 50);
        assert!((color[2] as i32 - 128).abs() < 50);
    }

    #[test]
    fn kmeans_error_cases() {
        let mut kmeans = KMeans::new(2);

        // Empty data should fail
        let empty_data = Array2::<f64>::zeros((0, 3));
        assert!(kmeans.fit(&empty_data).is_err());

        // k > samples should fail
        let small_data = array![[0.5, 0.5, 0.5]];
        let mut large_k = KMeans::new(5);
        assert!(large_k.fit(&small_data).is_err());

        // Predict without fit should fail
        let test_data = array![[0.5, 0.5, 0.5]];
        assert!(kmeans.predict(&test_data).is_err());
    }
}
