use super::clustering::KMeans;
use anyhow::Result;
use ndarray::{s, Array1, Array2};

/// Bayesian Gaussian Mixture Model for palette generation
/// Simplified implementation matching Python pyxelate's BGM behavior
#[derive(Debug, Clone)]
pub struct BayesianGaussianMixture {
    n_components: usize,
    max_iter: usize,
    tol: f64,
    #[allow(dead_code)]
    covariance_type: CovarianceType,
    weight_concentration_prior: f64,
    means: Option<Array2<f64>>,
    weights: Option<Array1<f64>>,
    covariances: Option<Array2<f64>>,
    converged: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum CovarianceType {
    Tied, // All components share the same covariance matrix
}

impl BayesianGaussianMixture {
    pub fn new(n_components: usize) -> Self {
        Self {
            n_components,
            max_iter: 100,
            tol: 1e-3,
            covariance_type: CovarianceType::Tied,
            weight_concentration_prior: 1.0,
            means: None,
            weights: None,
            covariances: None,
            converged: false,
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

    pub fn with_weight_concentration_prior(mut self, prior: f64) -> Self {
        self.weight_concentration_prior = prior;
        self
    }

    /// Fit BGM to RGB data
    pub fn fit(&mut self, data: &Array2<f64>) -> Result<()> {
        let (n_samples, n_features) = data.dim();

        if n_samples == 0 {
            return Err(anyhow::anyhow!("Cannot fit BGM on empty data"));
        }

        if self.n_components > n_samples {
            return Err(anyhow::anyhow!(
                "n_components ({}) cannot be larger than samples ({})",
                self.n_components,
                n_samples
            ));
        }

        // Initialize using KMeans
        let mut kmeans = KMeans::new(self.n_components);
        kmeans.fit(data)?;

        // Get initial means from KMeans
        let kmeans_centroids = kmeans.get_palette()?;
        let mut means = Array2::<f64>::zeros((self.n_components, n_features));
        for (i, color) in kmeans_centroids.iter().enumerate() {
            means[[i, 0]] = color[0] as f64 / 255.0;
            means[[i, 1]] = color[1] as f64 / 255.0;
            means[[i, 2]] = color[2] as f64 / 255.0;
        }

        // Initialize weights uniformly
        let mut weights =
            Array1::<f64>::from_elem(self.n_components, 1.0 / self.n_components as f64);

        // Initialize covariance (tied - single covariance for all components)
        let mut covariance = Array2::<f64>::eye(n_features) * 0.01; // Small initial variance

        // EM algorithm
        self.converged = false;
        let mut prev_log_likelihood = f64::NEG_INFINITY;

        for _iteration in 0..self.max_iter {
            // E-step: Compute responsibilities
            let responsibilities = self.e_step(data, &means, &weights, &covariance)?;

            // M-step: Update parameters
            let n_k = responsibilities.sum_axis(ndarray::Axis(0));

            // Update weights with Bayesian prior
            for k in 0..self.n_components {
                weights[k] = (n_k[k] + self.weight_concentration_prior - 1.0)
                    / (n_samples as f64
                        + self.n_components as f64 * self.weight_concentration_prior
                        - self.n_components as f64);
            }

            // Update means
            for k in 0..self.n_components {
                if n_k[k] > 0.0 {
                    for f in 0..n_features {
                        let mut weighted_sum = 0.0;
                        for i in 0..n_samples {
                            weighted_sum += responsibilities[[i, k]] * data[[i, f]];
                        }
                        means[[k, f]] = weighted_sum / n_k[k];
                    }
                }
            }

            // Update tied covariance
            covariance = self.update_tied_covariance(data, &means, &responsibilities, &n_k)?;

            // Compute log likelihood
            let log_likelihood =
                self.compute_log_likelihood(data, &means, &weights, &covariance)?;

            // Check convergence
            if (log_likelihood - prev_log_likelihood).abs() < self.tol {
                self.converged = true;
                break;
            }

            prev_log_likelihood = log_likelihood;
        }

        self.means = Some(means);
        self.weights = Some(weights);
        self.covariances = Some(covariance);

        Ok(())
    }

    /// E-step: Compute responsibilities
    fn e_step(
        &self,
        data: &Array2<f64>,
        means: &Array2<f64>,
        weights: &Array1<f64>,
        covariance: &Array2<f64>,
    ) -> Result<Array2<f64>> {
        let (n_samples, _) = data.dim();
        let mut responsibilities = Array2::<f64>::zeros((n_samples, self.n_components));

        for i in 0..n_samples {
            let point = data.slice(s![i, ..]);
            let mut weighted_probs = Vec::with_capacity(self.n_components);

            for k in 0..self.n_components {
                let mean = means.slice(s![k, ..]);
                let prob = self.gaussian_pdf(&point, &mean, covariance)?;
                weighted_probs.push(weights[k] * prob);
            }

            let total: f64 = weighted_probs.iter().sum();
            if total > 0.0 {
                for k in 0..self.n_components {
                    responsibilities[[i, k]] = weighted_probs[k] / total;
                }
            } else {
                // Fallback to uniform
                for k in 0..self.n_components {
                    responsibilities[[i, k]] = 1.0 / self.n_components as f64;
                }
            }
        }

        Ok(responsibilities)
    }

    /// Gaussian PDF (simplified for tied covariance)
    fn gaussian_pdf(
        &self,
        x: &ndarray::ArrayView1<f64>,
        mean: &ndarray::ArrayView1<f64>,
        covariance: &Array2<f64>,
    ) -> Result<f64> {
        // Simplified: use Euclidean distance with covariance scaling
        let mut dist_sq = 0.0;
        for i in 0..x.len() {
            let diff = x[i] - mean[i];
            dist_sq += diff * diff / (covariance[[i, i]] + 1e-6);
        }

        // Gaussian probability (unnormalized for efficiency)
        let prob = (-0.5 * dist_sq).exp();
        Ok(prob)
    }

    /// Update tied covariance matrix
    fn update_tied_covariance(
        &self,
        data: &Array2<f64>,
        means: &Array2<f64>,
        responsibilities: &Array2<f64>,
        n_k: &Array1<f64>,
    ) -> Result<Array2<f64>> {
        let (n_samples, n_features) = data.dim();
        let mut covariance = Array2::<f64>::zeros((n_features, n_features));

        for k in 0..self.n_components {
            if n_k[k] > 0.0 {
                for i in 0..n_samples {
                    let point = data.slice(s![i, ..]);
                    let mean = means.slice(s![k, ..]);

                    for f1 in 0..n_features {
                        for f2 in 0..n_features {
                            let diff1 = point[f1] - mean[f1];
                            let diff2 = point[f2] - mean[f2];
                            covariance[[f1, f2]] += responsibilities[[i, k]] * diff1 * diff2;
                        }
                    }
                }
            }
        }

        // Normalize by total samples and add regularization
        let total_weight: f64 = n_k.sum();
        if total_weight > 0.0 {
            for f1 in 0..n_features {
                for f2 in 0..n_features {
                    covariance[[f1, f2]] /= total_weight;
                }
                // Add regularization to diagonal
                covariance[[f1, f1]] += 1e-6;
            }
        }

        Ok(covariance)
    }

    /// Compute log likelihood
    fn compute_log_likelihood(
        &self,
        data: &Array2<f64>,
        means: &Array2<f64>,
        weights: &Array1<f64>,
        covariance: &Array2<f64>,
    ) -> Result<f64> {
        let (n_samples, _) = data.dim();
        let mut log_likelihood = 0.0;

        for i in 0..n_samples {
            let point = data.slice(s![i, ..]);
            let mut prob_sum = 0.0;

            for k in 0..self.n_components {
                let mean = means.slice(s![k, ..]);
                let prob = self.gaussian_pdf(&point, &mean, covariance)?;
                prob_sum += weights[k] * prob;
            }

            if prob_sum > 0.0 {
                log_likelihood += prob_sum.ln();
            }
        }

        Ok(log_likelihood)
    }

    /// Predict cluster probabilities for each sample
    pub fn predict_proba(&self, data: &Array2<f64>) -> Result<Array2<f64>> {
        let means = self
            .means
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("BGM not fitted yet"))?;
        let weights = self
            .weights
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("BGM not fitted yet"))?;
        let covariance = self
            .covariances
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("BGM not fitted yet"))?;

        self.e_step(data, means, weights, covariance)
    }

    /// Get the learned palette as RGB colors
    pub fn get_palette(&self) -> Result<Vec<[u8; 3]>> {
        let means = self
            .means
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("BGM not fitted yet"))?;

        let mut palette = Vec::with_capacity(self.n_components);

        for k in 0..self.n_components {
            let r = (means[[k, 0]].clamp(0.0, 1.0) * 255.0) as u8;
            let g = (means[[k, 1]].clamp(0.0, 1.0) * 255.0) as u8;
            let b = (means[[k, 2]].clamp(0.0, 1.0) * 255.0) as u8;
            palette.push([r, g, b]);
        }

        Ok(palette)
    }

    pub fn has_converged(&self) -> bool {
        self.converged
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ndarray::array;

    #[test]
    fn bgm_creates() {
        let bgm = BayesianGaussianMixture::new(2);
        assert_eq!(bgm.n_components, 2);
        assert!(!bgm.converged);
    }

    #[test]
    fn bgm_fits_simple_data() {
        let data = array![
            [0.1, 0.1, 0.1], // Cluster 1
            [0.15, 0.15, 0.15],
            [0.9, 0.9, 0.9], // Cluster 2
            [0.85, 0.85, 0.85]
        ];

        let mut bgm = BayesianGaussianMixture::new(2);
        let result = bgm.fit(&data);
        assert!(result.is_ok(), "BGM should fit successfully");

        let palette = bgm.get_palette().unwrap();
        assert_eq!(palette.len(), 2);
    }

    #[test]
    fn bgm_converges() {
        let data = array![
            [0.0, 0.0, 0.0],
            [0.1, 0.1, 0.1],
            [0.9, 0.9, 0.9],
            [1.0, 1.0, 1.0]
        ];

        let mut bgm = BayesianGaussianMixture::new(2).with_max_iter(50);

        bgm.fit(&data).unwrap();

        // BGM should converge on simple well-separated data
        assert!(bgm.has_converged(), "BGM should converge on simple data");
    }

    #[test]
    fn bgm_predict_proba() {
        let data = array![[0.1, 0.1, 0.1], [0.9, 0.9, 0.9]];

        let mut bgm = BayesianGaussianMixture::new(2);
        bgm.fit(&data).unwrap();

        let test_data = array![[0.05, 0.05, 0.05], [0.95, 0.95, 0.95]];

        let probs = bgm.predict_proba(&test_data).unwrap();
        assert_eq!(probs.dim(), (2, 2));

        // Each row should sum to approximately 1
        for i in 0..2 {
            let row_sum: f64 = (0..2).map(|j| probs[[i, j]]).sum();
            assert!(
                (row_sum - 1.0).abs() < 0.01,
                "Probabilities should sum to 1"
            );
        }
    }
}
