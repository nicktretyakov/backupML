use crate::core::errors::BackupResult;
use burn::nn::{Dropout, DropoutConfig, Linear, LinearConfig};
use burn::tensor::activation::relu;
use burn::{
    config::Config,
    module::Module,
    tensor::{Shape, Tensor, TensorData, backend::Backend},
};

#[derive(Module, Debug)]
pub struct BackupPriorityPredictor<B: Backend> {
    pub linear1: Linear<B>,
    pub linear2: Linear<B>,
    pub dropout: Dropout,
}

#[derive(Config, Debug, Default)]
pub struct BackupPriorityPredictorConfig {
    #[config(default = "5")]
    pub input_size: usize,
    #[config(default = "32")]
    pub hidden_size: usize,
    #[config(default = "0.2")]
    pub dropout: f64,
}

impl BackupPriorityPredictorConfig {
    pub fn init<B: Backend>(&self, device: &B::Device) -> BackupPriorityPredictor<B> {
        BackupPriorityPredictor {
            linear1: LinearConfig::new(self.input_size, self.hidden_size).init(device),
            linear2: LinearConfig::new(self.hidden_size, 1).init(device),
            dropout: DropoutConfig::new(self.dropout).init(),
        }
    }
}

impl<B: Backend> BackupPriorityPredictor<B> {
    pub fn new(device: &B::Device) -> Self {
        BackupPriorityPredictorConfig::default().init(device)
    }

    pub fn forward(&self, input: Tensor<B, 2>) -> Tensor<B, 2> {
        let x = self.linear1.forward(input);
        let x = relu(x);
        let x = self.dropout.forward(x);
        self.linear2.forward(x)
    }

    pub fn predict(&self, features: &[f32]) -> BackupResult<f32> {
        let device = B::Device::default();
        let tensor = Tensor::from_data(
            TensorData::new(features.to_vec(), Shape::new([1, features.len()])),
            &device,
        );
        let output = self.forward(tensor);
        let data = output.into_data();

        let values = data.to_vec::<f32>().unwrap_or(vec![0.5]);

        Ok(values[0].clamp(0.0, 1.0))
    }

    pub fn predict_batch(&self, features: &[Vec<f32>]) -> BackupResult<Vec<f32>> {
        if features.is_empty() {
            return Ok(Vec::new());
        }

        let device = B::Device::default();
        let batch_size = features.len();
        let feature_count = features[0].len();
        let flat_features: Vec<f32> = features.iter().flatten().cloned().collect();

        let tensor = Tensor::from_data(
            TensorData::new(flat_features, Shape::new([batch_size, feature_count])),
            &device,
        );

        let output = self.forward(tensor);
        let data = output.into_data();

        let values = data.to_vec::<f32>().unwrap_or_default();

        Ok(values.iter().map(|v| v.clamp(0.0, 1.0)).collect())
    }
}
