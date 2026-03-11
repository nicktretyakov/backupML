use crate::core::errors::BackupResult;
use burn::nn::{Linear, LinearConfig};
use burn::tensor::activation::relu;
use burn::{
    module::Module,
    tensor::{Shape, Tensor, TensorData, backend::Backend},
};

#[derive(Module, Debug)]
pub struct AnomalyDetectionAutoencoder<B: Backend> {
    pub encoder: Linear<B>,
    pub decoder: Linear<B>,
}

impl<B: Backend> AnomalyDetectionAutoencoder<B> {
    pub fn new(input_size: usize, latent_size: usize, device: &B::Device) -> Self {
        Self {
            encoder: LinearConfig::new(input_size, latent_size).init(device),
            decoder: LinearConfig::new(latent_size, input_size).init(device),
        }
    }

    pub fn encode(&self, input: Tensor<B, 2>) -> Tensor<B, 2> {
        let x = self.encoder.forward(input);
        relu(x)
    }

    pub fn decode(&self, latent: Tensor<B, 2>) -> Tensor<B, 2> {
        self.decoder.forward(latent)
    }

    pub fn forward(&self, input: Tensor<B, 2>) -> Tensor<B, 2> {
        let latent = self.encode(input.clone());
        self.decode(latent)
    }

    pub fn detect_anomaly(&self, data: &[f32], threshold: f32) -> BackupResult<bool> {
        let device = B::Device::default();
        let tensor = Tensor::from_data(
            TensorData::new(data.to_vec(), Shape::new([1, data.len()])),
            &device,
        );

        // Clone tensor before using it in forward
        let reconstructed = self.forward(tensor.clone());
        let diff = tensor - reconstructed;
        let error = diff.powf_scalar(2.0).mean();
        let error_data = error.into_data();

        let values = error_data.to_vec::<f32>().unwrap_or(vec![0.0]);

        Ok(values[0] > threshold)
    }
}
